(function () {
    if (window.__RENRS_BRIDGE__) return;
    window.__RENRS_BRIDGE__ = true;

    var nativeFetch = window.fetch ? window.fetch.bind(window) : null;
    var pending = new Map();
    var seq = 0;

    function getIpc() {
        if (window.ipc) return window.ipc;
        if (window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.ipc)
            return window.webkit.messageHandlers.ipc;
        return null;
    }

    window.__resolveFetch = function (payload) {
        var p = pending.get(payload.id);
        if (!p) return;
        pending.delete(payload.id);
        var status = payload.status || 200;
        var body = (status === 204 || status === 205 || status === 304)
            ? null : (payload.body == null ? "" : payload.body);
        p.resolve(new Response(body, { status: status, headers: payload.headers || {} }));
    };
    // 格式化输出 Body
    function serializeBody(b) {
        if (b == null) return null;
        if (typeof b === "string") return b;
        if (b instanceof URLSearchParams) return b.toString();
        if (b instanceof ArrayBuffer) return new TextDecoder().decode(new Uint8Array(b));
        if (ArrayBuffer.isView(b)) return new TextDecoder().decode(new Uint8Array(b.buffer, b.byteOffset, b.byteLength));
        if (typeof Blob !== "undefined" && b instanceof Blob) throw new Error("renrs bridge: Blob body not supported");
        if (typeof FormData !== "undefined" && b instanceof FormData) throw new Error("renrs bridge: FormData body not supported");
        return JSON.stringify(b);
    }
    // 格式化输出 Headers
    function normalizeHeaders(h) {
        if (!h) return null;
        if (typeof Headers !== "undefined" && h instanceof Headers) {
            var o = {}; h.forEach(function (v, k) { o[k] = v; }); return o;
        }
        if (Array.isArray(h)) { var o2 = {}; h.forEach(function (kv) { o2[kv[0]] = kv[1]; }); return o2; }
        return h;
    }

    window.fetch = function (input, init) {
        var ipc = getIpc();
        // 如果非 wry 启动，则直接原生 fetch
        if (!ipc || !nativeFetch) return nativeFetch(input, init);

        var urlStr, reqMethod = null;
        if (typeof Request !== "undefined" && input instanceof Request) {
            urlStr = input.url;
            reqMethod = input.method;
        } else {
            urlStr = String(input);
        }
        var u = new URL(urlStr, location.href);

        // 只拦截本应用自定义协议下的 /api/* 和 ./api/；静态资源和外部 URL 一律放行走原生
        var internal = (u.origin === location.origin) || (u.protocol === "renrs:");
        if (!internal || !u.pathname.startsWith("/api/") || !u.pathname.startsWith("./api/")) {
            return nativeFetch(input, init);
        }

        var method = (((init && init.method) || reqMethod || "GET") + "").toUpperCase();
        var body = serializeBody(init ? init.body : undefined);
        var headers = normalizeHeaders(init && init.headers);
        var id = ++seq;

        return new Promise(function (resolve, reject) {
            pending.set(id, { resolve: resolve, reject: reject });
            ipc.postMessage(JSON.stringify({
                __ipc: true,
                id: id,
                method: method,
                path: u.pathname,
                query: u.search || "",
                headers: headers,
                body: body,
            }));
            // 兜底：Rust 忘了回推时别让 await 永久挂死
            setTimeout(function () {
                if (pending.has(id)) {
                    pending.delete(id);
                    reject(new Error("renrs bridge: ipc timeout for " + u.pathname));
                }
            }, 30000);
        });
    };
})();