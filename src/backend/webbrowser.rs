use super::*;
use axum::{
    Extension, Router,
    http::{StatusCode, header},
    response::{
        Html, IntoResponse, Response, Sse,
        sse::{Event, KeepAlive},
    },
    routing::{get, post},
};
use futures_util::{Stream, StreamExt, stream};
use std::{
    convert::Infallible,
    sync::{Arc, mpsc},
};
use tower_http::cors::{Any, CorsLayer};
#[derive(PartialEq, Eq)]
enum UserEvent {
    Exit,
}
type EventCallback = Arc<dyn Fn(UserEvent) + Send + Sync + 'static>;
async fn exit(Extension(callback): Extension<EventCallback>) -> StatusCode {
    callback(UserEvent::Exit);
    return StatusCode::OK;
}
async fn unlock_achievement() -> StatusCode {
    return StatusCode::OK;
}
async fn init_backend(name: String) -> Response {
    fn init_error_response(err: impl std::fmt::Debug) -> Response {
        (
            StatusCode::BAD_REQUEST,
            [(header::CONTENT_TYPE, "application/json")],
            serde_json::json!({
                "id": 1000,
                "status": 400,
                "headers": "text/plain",
                "body": format!("Lifecycle run failed in init backend! the error is: {:?}", err),
            })
            .to_string(),
        )
            .into_response()
    }
    if ENC_RRS_HASHMAP.get().is_some() {
        return (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/json")],
            serde_json::json!({
                "id": 1010,
                "status": 200,
                "headers": "text/plain",
                "body": "Lifecycle run success to init backend",
            })
            .to_string(),
        )
            .into_response();
    }
    let file = match crate::utils::path::get_enc_rrs_file(&name) {
        Ok(f) => f,
        Err(e) => return init_error_response(e),
    };
    let key = match crate::crypt::decrypt_aes_key(crate::utils::constant::AES_KEY) {
        Ok(k) => k,
        Err(e) => return init_error_response(e),
    };
    let dec = match crate::crypt::decrypt_to_memory(&key, file) {
        Ok(d) => d,
        Err(e) => return init_error_response(e),
    };
    ENC_RRS_HASHMAP.set(dec).unwrap();
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({
            "id": 1010,
            "status": 200,
            "headers": "text/plain",
            "body": "Lifecycle run success to init backend",
        })
        .to_string(),
    )
        .into_response()
}
async fn test_receive_stream(body: String) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let stream = stream::iter(body.chars().collect::<Vec<char>>()).then(|c| async move {
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        Ok::<_, Infallible>(Event::default().data(c.to_string()))
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}
fn run_backend_server(tx: mpsc::Sender<UserEvent>, callback: EventCallback) {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let cors = CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any);
        let app = Router::new()
            .route(
                "/",
                get(async || -> Html<&'static str> { Html(INDEX_HTML) }),
            )
            .route(
                "/icon.png",
                get(async || {
                    (
                        StatusCode::OK,
                        [(header::CONTENT_TYPE, "image/png")],
                        WINDOW_ICON,
                    )
                }),
            )
            .route(
                "/index.css",
                get(async || {
                    (
                        StatusCode::OK,
                        [(header::CONTENT_TYPE, "text/css")],
                        INDEX_CSS,
                    )
                }),
            )
            .route(
                "/index.js",
                get(async || {
                    (
                        StatusCode::OK,
                        [(header::CONTENT_TYPE, "text/javascript")],
                        INDEX_JS,
                    )
                }),
            )
            .route(
                "/util.js",
                get(async || {
                    (
                        StatusCode::OK,
                        [(header::CONTENT_TYPE, "text/javascript")],
                        UTIL_JS,
                    )
                }),
            )
            .route(
                "/backend.js",
                get(async || {
                    (
                        StatusCode::OK,
                        [(header::CONTENT_TYPE, "text/javascript")],
                        BACKEND_JS,
                    )
                }),
            )
            .route("/api/exit", get(exit))
            .route("/api/unlock_achievement", get(unlock_achievement))
            .route("/api/init_backend", post(init_backend))
            .route("/api/test_receive_stream", post(test_receive_stream))
            .fallback(get(async || {
                (
                    StatusCode::NOT_FOUND,
                    [(header::CONTENT_TYPE, "text/html")],
                    HTML_404,
                )
            }))
            .layer(cors)
            .layer(Extension(callback));
        let addr = "127.0.0.1:8899";
        let listener = tokio::net::TcpListener::bind(addr)
            .await
            .expect("Failed to bind port 8899");
        log::info!("backend launch success, port: 8899");
        if let Err(e) = axum::serve(listener, app).await {
            log::error!("Server error: {}", e);
        }
        let url = "http://localhost:8899";
        if let Err(e) = webbrowser::open(url) {
            log::error!(
                "Cannot open default browser: {:?}, please open it manually: {}",
                e,
                url
            );
        } else {
            log::info!("Open browser success! service launch in {}", url)
        }
    });
}
pub fn run() {
    let (tx, rx) = mpsc::channel();
    let event_callback = Arc::new(move |event| match event {
        UserEvent::Exit => {
            let _ = tx.send(UserEvent::Exit);
        }
        _ => (),
    });
    std::thread::spawn(move || {
        run_backend_server(tx1, event_callback);
    });
    while (true) {
        if rx.recv().unwrap() == UserEvent::Exit {
            return;
        }
    }
}
