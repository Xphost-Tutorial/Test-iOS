#[allow(unused_imports)]
use crate::utils::constant::*;

const WINDOW_ICON: &[u8] = include_bytes!("../icon.png");
const INDEX_HTML: &str = include_str!("./frontend/index.html");
const INDEX_CSS: &str = include_str!("./frontend/index.css");
const INDEX_JS: &str = include_str!("./frontend/index.js");
const UTIL_JS: &str = include_str!("./frontend/util.js");
const BACKEND_JS: &str = include_str!("./frontend/backend.js");
const HTML_404: &str = include_str!("./frontend/404.html");

static ENC_RRS_HASHMAP: std::sync::OnceLock<std::collections::HashMap<String, Vec<u8>>> =
    std::sync::OnceLock::new();

#[cfg(all(feature = "enable-desktop", feature = "enable-webbrowser"))]
pub mod my_window {
    pub fn run() {
        compile_error!(
            "Cannot enable two-show \"enable-desktop\" and \"enable-webbrowser\" features! it's cannot to compiler!!"
        );
    }
}
#[cfg(all(not(feature = "enable-desktop"), not(feature = "enable-webbrowser")))]
pub mod my_window {
    pub fn run() {
        compile_error!("Cannot enable non-window features! it's cannot to compiler!!");
    }
}
#[cfg(all(
    any(
        all(feature = "enable-desktop", not(feature = "enable-webbrowser")),
        all(feature = "enable-webbrowser", not(feature = "enable-desktop"))
    ),
    any(
        not(any(
            target_os = "windows",
            target_os = "macos",
            all(target_os = "linux", target_arch = "x86_64"),
            all(target_os = "linux", target_arch = "aarch64"),
            target_os = "android",
            target_os = "ios"
        )),
        all(
            any(
                target_os = "windows",
                target_os = "macos",
                all(target_os = "linux", target_arch = "x86_64"),
                all(target_os = "linux", target_arch = "aarch64")
            ),
            feature = "enable-webbrowser"
        )
    )
))]
pub mod my_window {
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
        Pass,
        ExitWindow,
    }
    type EventCallback = Arc<dyn Fn(UserEvent) + Send + Sync + 'static>;
    async fn exit_window(Extension(callback): Extension<EventCallback>) -> StatusCode {
        callback(UserEvent::ExitWindow);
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
            ).into_response()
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
    async fn test_receive_stream(
        body: String,
    ) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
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
                .route("/api/exit", get(exit_window))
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
            tx.send(UserEvent::Pass).unwrap();
            if let Err(e) = axum::serve(listener, app).await {
                log::error!("Server error: {}", e);
            }
        });
    }
    pub fn run() {
        let (tx1, rx1) = mpsc::channel();
        let (tx2, rx2) = mpsc::channel();
        let event_callback = Arc::new(move |event| match event {
            UserEvent::ExitWindow => {
                let _ = tx2.send(UserEvent::ExitWindow);
            }
            _ => (),
        });
        std::thread::spawn(move || {
            run_backend_server(tx1, event_callback);
        });
        rx1.recv().unwrap();
        log::info!("get backend signal, start init window!");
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
        if rx2.recv().unwrap() == UserEvent::ExitWindow {
            return;
        }
    }
}
#[cfg(all(
    any(
        all(feature = "enable-desktop", not(feature = "enable-webbrowser")),
        all(feature = "enable-webbrowser", not(feature = "enable-desktop"))
    ),
    any(
        any(target_os = "android", target_os = "ios"),
        all(
            any(
                target_os = "windows",
                target_os = "macos",
                all(target_os = "linux", target_arch = "x86_64"),
                all(target_os = "linux", target_arch = "aarch64")
            ),
            feature = "enable-desktop"
        )
    )
))]
pub mod my_window {
    use super::*;
    use crate::steamworks::steamworks::unlock_achievement;
    use tao::{
        event::{Event, StartCause, WindowEvent},
        event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget},
        window::{Window, WindowBuilder},
    };
    use wry::{WebView, WebViewBuilder, http::Response};
    #[derive(PartialEq, Eq)]
    enum UserEvent {
        ExitWindow,
        FullScreen,
        ExitScreen,
        IpcResponse { payload: String },
        UnlockSteamAchievement { name: String },
    }
    pub fn run() {
        let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
        let event_proxy = event_loop.create_proxy();
        log::info!("get backend signal, start init window!");
        let mut window = None;
        let mut webview = None;
        event_loop.run(move |event, event_loop, control_flow| {
            *control_flow = ControlFlow::Wait;
            match event {
                Event::NewEvents(StartCause::Init) => {
                    let win = build_window(event_loop).unwrap();
                    webview.replace(build_webview(&win, event_proxy.clone()).unwrap());
                    window.replace(win);
                    webview
                        .as_ref()
                        .unwrap()
                        .evaluate_script(r#"window.__REN_RS_BACKEND__ = true"#)
                        .unwrap();
                    crate::steamworks::steamworks::init().expect("Cannot initialized Steamworks!");
                }
                Event::WindowEvent {
                    event: WindowEvent::CloseRequested { .. },
                    ..
                } => {
                    webview.take();
                    *control_flow = ControlFlow::Exit;
                }
                Event::UserEvent(UserEvent::ExitWindow) => {
                    webview.take();
                    *control_flow = ControlFlow::Exit;
                }
                Event::UserEvent(UserEvent::FullScreen) => {
                    if let Some(window) = window.as_ref() {
                        window.set_fullscreen(Some(tao::window::Fullscreen::Borderless(None)));
                    }
                }
                Event::UserEvent(UserEvent::ExitScreen) => {
                    if let Some(window) = window.as_ref() {
                        window.set_fullscreen(None);
                    }
                }
                Event::UserEvent(UserEvent::UnlockSteamAchievement { name }) => {
                    if let Err(e) = unlock_achievement(name.as_str()) {
                        log::error!("Error: Steam unlock achievement error: {:?}", e);
                    };
                }
                Event::UserEvent(UserEvent::IpcResponse { payload }) => {
                    if let Some(webview) = webview.as_ref() {
                        let js = format!("window.__resolveFetch({});", payload);
                        let _ = webview.evaluate_script(&js);
                    }
                }
                _ => (),
            }
        });
    }

    // 使用 IPC 进行通信。
    fn handle_ipc(event_proxy: &EventLoopProxy<UserEvent>, msg: &str) {
        use serde_json::Value;

        let msg: Value = serde_json::from_str(msg).unwrap_or(Value::Null);
        if msg.get("__ipc") != Some(&Value::Bool(true)) {
            return;
        }
        let id = msg["id"].as_u64().unwrap_or(0);
        let method = msg["method"].as_str().unwrap_or("GET").to_string();
        let path = msg["path"].as_str().unwrap_or("/").to_string();
        let query = msg["query"].as_str().unwrap_or("").to_string();
        let body = msg["body"].as_str().unwrap_or("").to_string();
        let _ = (&method, &query);

        let (status, headers, resp_body): (u16, Value, String) = match path.as_str() {
            "/api/exit" => {
                let _ = event_proxy.send_event(UserEvent::ExitWindow);
                (
                    200,
                    serde_json::json!({"Content-Type": "text/plain"}),
                    "200".into(),
                )
            }
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            "/api/fullscreen" => {
                let _ = event_proxy.send_event(if body == "1" {
                    UserEvent::FullScreen
                } else {
                    UserEvent::ExitScreen
                });
                (
                    200,
                    serde_json::json!({"Content-Type": "text/plain"}),
                    "200".into(),
                )
            }
            "/api/echo" => (
                200,
                serde_json::json!({"Content-Type": "application/json"}),
                serde_json::json!({
                    "method": method, "path": path, "query": query, "body": body
                })
                .to_string(),
            ),
            "/api/unlock_achievement" => {
                let _ = event_proxy.send_event(UserEvent::UnlockSteamAchievement { name: body });
                (
                    200,
                    serde_json::json!({"Content-Type": "text/plain"}),
                    "200".into(),
                )
            }
            "/api/init_backend" => {
                fn init_error_response(err: impl std::fmt::Debug) -> (u16, Value, String) {
                    (
                        400,
                        serde_json::json!({"Content-Type": "text/plain"}),
                        format!(
                            "Lifecycle run failed in init backend! the error is: {:?}",
                            err
                        )
                        .to_string(),
                    )
                }
                let run_init = || -> Result<(), Box<dyn std::error::Error>> {
                    let file = crate::utils::path::get_enc_rrs_file(body.as_str())?;
                    let key = crate::crypt::decrypt_aes_key(crate::utils::constant::AES_KEY)?;
                    let dec = crate::crypt::decrypt_to_memory(&key, file)?;
                    ENC_RRS_HASHMAP.set(dec).unwrap();
                    Ok(())
                };
                if ENC_RRS_HASHMAP.get().is_some() {
                    (
                        200,
                        serde_json::json!({"Content-Type": "text/plain"}),
                        "Lifecycle run success to init backend".to_string(),
                    )
                } else {
                    match run_init() {
                        Ok(()) => (
                            200,
                            serde_json::json!({"Content-Type": "text/plain"}),
                            "Lifecycle run success to init backend".to_string(),
                        ),
                        Err(e) => init_error_response(e),
                    }
                }
            }
            _ => (
                404,
                serde_json::json!({"Content-Type": "text/plain"}),
                format!("ipc: no route for {}", path),
            ),
        };
        // 将返回值往回推
        let payload = serde_json::json!({
            "id": id,
            "status": status,
            "headers": headers,
            "body": resp_body,
        });
        let _ = event_proxy.send_event(UserEvent::IpcResponse {
            payload: payload.to_string(),
        });
    }
    fn build_window(
        event_loop: &EventLoopWindowTarget<UserEvent>,
    ) -> Result<Window, Box<dyn std::error::Error>> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let window = WindowBuilder::new()
            .with_inner_size(tao::dpi::LogicalSize::new(1280.0, 720.0))
            .with_title(PACKAGE_NAME)
            .with_window_icon(if let Ok(img) = image::load_from_memory(WINDOW_ICON) {
                let rgba = img
                    .resize(64, 64, image::imageops::FilterType::Nearest)
                    .to_rgba8();
                tao::window::Icon::from_rgba(rgba.into_raw(), 64, 64).ok()
            } else {
                None
            })
            .build(&event_loop)?;
        #[cfg(any(target_os = "android", target_os = "ios"))]
        let window = WindowBuilder::new()
            .with_title(PACKAGE_NAME)
            .build(&event_loop)?;
        Ok(window)
    }
    fn build_webview(
        window: &Window,
        event_proxy: EventLoopProxy<UserEvent>,
    ) -> Result<WebView, Box<dyn std::error::Error>> {
        let builder = WebViewBuilder::new()
            .with_background_color((0, 0, 0, 255))
            .with_url("renrs://localhost/")
            .with_initialization_script(include_str!("./utils/ipc.js"))
            .with_ipc_handler(move |request| {
                handle_ipc(&event_proxy.clone(), request.body());
            })
            .with_custom_protocol("renrs".to_string(), |_, request| {
                let path = request.uri().path().to_string();
                // let body = String::from_utf8(request.body().clone()).unwrap();
                match path.as_str() {
                    "/" => {
                        return Response::builder()
                            .status(200)
                            .header("Content-Type", "text/html")
                            .body(INDEX_HTML.as_bytes().into())
                            .unwrap();
                    }
                    "/icon.png" => {
                        return Response::builder()
                            .status(200)
                            .header("Content-Type", "image/png")
                            .body(WINDOW_ICON.into())
                            .unwrap();
                    }
                    "/index.css" => {
                        return Response::builder()
                            .status(200)
                            .header("Content-Type", "text/css")
                            .body(INDEX_CSS.as_bytes().into())
                            .unwrap();
                    }
                    "/index.js" => {
                        return Response::builder()
                            .status(200)
                            .header("Content-Type", "text/javascript")
                            .body(INDEX_JS.as_bytes().into())
                            .unwrap();
                    }
                    "/util.js" => {
                        return Response::builder()
                            .status(200)
                            .header("Content-Type", "text/javascript")
                            .body(UTIL_JS.as_bytes().into())
                            .unwrap();
                    }
                    "/backend.js" => {
                        return Response::builder()
                            .status(200)
                            .header("Content-Type", "text/javascript")
                            .body(BACKEND_JS.as_bytes().into())
                            .unwrap();
                    }
                    _ => {
                        return Response::builder()
                            .status(404)
                            .header("Content-Type", "text/html")
                            .body(HTML_404.as_bytes().into())
                            .unwrap();
                    }
                }
            });
        #[cfg(any(
            target_os = "windows",
            target_os = "macos",
            target_os = "ios",
            target_os = "android"
        ))]
        let webview = builder.build(&window)?;
        #[cfg(not(any(
            target_os = "windows",
            target_os = "macos",
            target_os = "ios",
            target_os = "android"
        )))]
        let webview = {
            use tao::platform::unix::WindowExtUnix;
            use wry::WebViewBuilderExtUnix;
            let vbox = window.default_vbox().unwrap();
            builder.build_gtk(vbox)?
        };
        Ok(webview)
    }
}
