//! Rust in front of Node, rather than behind it.
//!
//! The first arrangement had Rust reachable only *through* Next: a request hit
//! Node's HTTP stack, went through the app router, crossed N-API as JSON with a
//! base64 body, ran in Rust, and came back out the same way. Every Rust
//! response paid for the whole Node pipeline plus two serializations — so Rust
//! could not be faster than Node at anything, by construction.
//!
//! Inverted, Rust terminates the connection. Requests it owns are answered
//! without Node existing on the path at all; everything else is proxied
//! upstream. Node keeps rendering React, and stops being a tax on the routes it
//! is not involved in.
//!
//! ```text
//!   before:  client → Node → N-API → Rust → N-API → Node → client
//!   after:   client → Rust → client                    (Rust routes)
//!            client → Rust → Node → Rust → client      (everything else)
//! ```

use std::convert::Infallible;
use std::net::SocketAddr;
use std::time::Instant;

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::client::legacy::Client;
use hyper_util::rt::{TokioExecutor, TokioIo};
use tokio::net::TcpListener;

type BoxBody = http_body_util::combinators::BoxBody<Bytes, hyper::Error>;

fn full(body: impl Into<Bytes>) -> BoxBody {
    Full::new(body.into()).map_err(|e| match e {}).boxed()
}

/// Matches a concrete path against a registered route pattern.
///
/// Patterns come from `#[next::route]` and use `{name}` for a single segment,
/// the same spelling the file-based router uses.
fn matches(pattern: &str, path: &str) -> bool {
    let mut p = pattern.split('/');
    let mut a = path.split('/');
    loop {
        match (p.next(), a.next()) {
            (None, None) => return true,
            (Some(pp), Some(aa)) => {
                let is_param = pp.starts_with('{') && pp.ends_with('}');
                if !is_param && pp != aa {
                    return false;
                }
                if is_param && aa.is_empty() {
                    return false;
                }
            }
            _ => return false,
        }
    }
}

fn rust_route_for(method: &str, path: &str) -> Option<&'static str> {
    next_rs::route::routes()
        .into_iter()
        .find(|r| r.method == method && matches(r.path, path))
        .map(|r| r.path)
}

struct Upstream {
    client: Client<hyper_util::client::legacy::connect::HttpConnector, BoxBody>,
    authority: String,
}

/// Forwards a request to the Next server and streams the response back.
async fn proxy(up: &Upstream, req: Request<Incoming>) -> Response<BoxBody> {
    let (parts, body) = req.into_parts();
    let path_and_query = parts
        .uri
        .path_and_query()
        .map(|p| p.as_str().to_owned())
        .unwrap_or_else(|| "/".to_owned());

    let uri = format!("http://{}{}", up.authority, path_and_query);
    let collected = match body.collect().await {
        Ok(c) => c.to_bytes(),
        Err(_) => Bytes::new(),
    };

    let mut builder = Request::builder().method(parts.method.clone()).uri(uri);
    for (name, value) in &parts.headers {
        // `host` must name the upstream, not us, or Next builds wrong URLs.
        if name == hyper::header::HOST {
            continue;
        }
        builder = builder.header(name, value);
    }

    let forwarded = match builder.body(full(collected)) {
        Ok(r) => r,
        Err(_) => return error(StatusCode::BAD_GATEWAY, "bad upstream request"),
    };

    match up.client.request(forwarded).await {
        Ok(res) => {
            let (mut parts, body) = res.into_parts();

            let is_html = parts
                .headers
                .get(hyper::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .is_some_and(|v| v.starts_with("text/html"));

            if !is_html {
                return Response::from_parts(
                    parts,
                    body.map_err(|e| panic!("upstream body: {e}")).boxed(),
                );
            }

            let collected = match body.collect().await {
                Ok(c) => c.to_bytes(),
                Err(_) => return error(StatusCode::BAD_GATEWAY, "upstream body failed"),
            };
            let spliced = splice_islands(collected).await;

            // The body changed length, so a stale content-length would truncate it.
            parts.headers.remove(hyper::header::CONTENT_LENGTH);
            Response::from_parts(parts, full(spliced))
        }
        Err(e) => error(StatusCode::BAD_GATEWAY, format!("upstream unreachable: {e}")),
    }
}

fn error(status: StatusCode, message: impl Into<Bytes>) -> Response<BoxBody> {
    Response::builder()
        .status(status)
        .header("content-type", "text/plain; charset=utf-8")
        .body(full(message))
        .expect("static error response")
}

/// Substitutes island placeholders in a proxied HTML response.
///
/// Next emits `<div data-rust-island="id" data-rust-props="base64"></div>` and
/// nothing else — the island markup never enters the React tree, so it is not
/// serialized into the Flight payload, and there is no second copy of it in the
/// document. The edge fills each placeholder on the way out, in document order,
/// so the browser never sees a hole and nothing reflows.
///
/// The body is buffered rather than streamed. A placeholder can straddle a
/// chunk boundary, and carrying a partial match across chunks is only worth the
/// complexity if the upstream streams meaningfully — these pages are
/// prerendered, so Next hands over the whole document at once anyway.
async fn splice_islands(body: Bytes) -> Bytes {
    let Ok(text) = std::str::from_utf8(&body) else { return body };
    if !text.contains("data-rust-island=") {
        return body;
    }

    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(start) = rest.find("<div data-rust-island=\"") {
        out.push_str(&rest[..start]);
        let tail = &rest[start..];

        // The placeholder is always self-closed by React as `></div>`.
        let Some(end) = tail.find("></div>") else {
            out.push_str(tail);
            return Bytes::from(out);
        };
        let tag = &tail[..end];
        rest = &tail[end + "></div>".len()..];

        match (attr(tag, "data-rust-island"), attr(tag, "data-rust-props")) {
            (Some(id), Some(encoded)) => match render_island_html(id, encoded).await {
                Some(html) => out.push_str(&html),
                // A failed island leaves nothing behind rather than a broken
                // placeholder; the page is still coherent without it.
                None => eprintln!("[next:rust] island `{id}` failed to render"),
            },
            _ => out.push_str(tag),
        }
    }

    out.push_str(rest);
    Bytes::from(out)
}

/// Reads `name="value"` out of a tag fragment.
fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let key = format!("{name}=\"");
    let at = tag.find(&key)? + key.len();
    let end = tag[at..].find('"')? + at;
    Some(&tag[at..end])
}

/// Rendered islands, keyed on id + encoded props.
///
/// An island is a pure function of its props, so the same placeholder always
/// produces the same HTML. Without this the edge re-renders all five on every
/// request, which is most of what splicing costs.
static ISLAND_CACHE: std::sync::LazyLock<
    std::sync::RwLock<std::collections::HashMap<String, String>>,
> = std::sync::LazyLock::new(|| std::sync::RwLock::new(std::collections::HashMap::new()));

async fn render_island_html(id: &str, props_b64: &str) -> Option<String> {
    let key = format!("{id}:{props_b64}");
    if let Some(hit) = ISLAND_CACHE.read().ok()?.get(&key) {
        return Some(hit.clone());
    }
    use base64::Engine as _;
    let raw = base64::engine::general_purpose::STANDARD.decode(props_b64).ok()?;
    let props: serde_json::Value = serde_json::from_slice(&raw).ok()?;

    let fragment = next_rs::island::render(id, props).await.ok()?;
    let mut html = String::new();
    for segment in &fragment.segments {
        match segment {
            next_rs::Segment::Html { html: h } => html.push_str(h),
            // A slot means the island needed React, so Next should not have
            // emitted a placeholder for it. Nothing sensible to put here.
            next_rs::Segment::Slot(_) => return None,
        }
    }

    if let Ok(mut cache) = ISLAND_CACHE.write() {
        cache.insert(key, html.clone());
    }
    Some(html)
}

/// Serves a slotless island straight from the edge.
///
/// An island whose slots are all filled by React needs React somewhere. One
/// with no slots needs nothing but Rust — its fragment is already complete
/// HTML — so Node never has to be involved. Six of this app's eight islands are
/// in that category.
async fn serve_island(id: &str) -> Option<Response<BoxBody>> {
    let def = next_rs::island::find(id)?;
    if !def.slots.is_empty() {
        return None; // needs React to fill a slot; not ours to answer
    }

    let started = Instant::now();
    let fragment = next_rs::island::render(id, serde_json::Value::Object(Default::default()))
        .await
        .ok()?;

    let mut html = String::new();
    for segment in &fragment.segments {
        if let next_rs::Segment::Html { html: h } = segment {
            html.push_str(h);
        }
    }

    Some(
        Response::builder()
            .status(StatusCode::OK)
            .header("content-type", "text/html; charset=utf-8")
            .header("x-rust-island", id.to_owned())
            .header("x-rust-us", started.elapsed().as_micros().to_string())
            .body(full(html))
            .ok()?,
    )
}

async fn handle(
    up: &'static Upstream,
    req: Request<Incoming>,
) -> Result<Response<BoxBody>, Infallible> {
    let method = req.method().as_str().to_owned();
    let path = req.uri().path().to_owned();

    // `/_island/<id>` — a slotless island, rendered and served without Node.
    if let Some(id) = path.strip_prefix("/_island/") {
        if let Some(res) = serve_island(id).await {
            return Ok(res);
        }
    }

    // Does Rust own this route? If so Node never sees the request.
    let Some(pattern) = rust_route_for(&method, &path) else {
        return Ok(proxy(up, req).await);
    };

    let started = Instant::now();
    let (parts, body) = req.into_parts();
    let bytes = body.collect().await.map(|c| c.to_bytes()).unwrap_or_default();

    let mut builder = next_rs::route::Request::builder()
        .method(parts.method.as_str())
        .uri(parts.uri.to_string());
    for (name, value) in &parts.headers {
        builder = builder.header(name.as_str(), value.as_bytes());
    }
    let inner = match builder.body(bytes.to_vec()) {
        Ok(r) => r,
        Err(_) => return Ok(error(StatusCode::BAD_REQUEST, "malformed request")),
    };

    match next_rs::route::dispatch(pattern, &method, inner).await {
        Ok(res) => {
            let (rparts, rbody) = res.into_parts();
            let mut out = Response::builder().status(rparts.status);
            for (name, value) in &rparts.headers {
                out = out.header(name, value);
            }
            // Cheap to add and it makes the routing decision visible in a
            // response, which is otherwise invisible from the client side.
            out = out.header("x-rust-route", pattern);
            out = out.header("x-rust-us", started.elapsed().as_micros().to_string());
            Ok(out.body(full(rbody)).unwrap_or_else(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "encode failed")))
        }
        Err(e) => Ok(error(StatusCode::INTERNAL_SERVER_ERROR, e.message)),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(3000);
    let upstream_port: u16 = std::env::var("UPSTREAM_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(port + 1000);

    let up: &'static Upstream = Box::leak(Box::new(Upstream {
        client: Client::builder(TokioExecutor::new())
            // Keep-alive to Node matters: without it every proxied request pays
            // a fresh TCP handshake and the edge looks like the bottleneck.
            .pool_idle_timeout(std::time::Duration::from_secs(30))
            .pool_max_idle_per_host(64)
            .build({
                let mut c = hyper_util::client::legacy::connect::HttpConnector::new();
                // Same reasoning for the upstream leg.
                c.set_nodelay(true);
                c
            }),
        authority: format!("127.0.0.1:{upstream_port}"),
    }));

    // Force the linker to keep `app-server`'s registrations; see `feeds::linked`.
    let posts = app_server::feeds::linked();

    let owned: Vec<String> = next_rs::route::routes()
        .into_iter()
        .map(|r| format!("{} {}", r.method, r.path))
        .collect();

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = TcpListener::bind(addr).await?;
    eprintln!(
        "[next:rust] edge on http://{addr}, upstream 127.0.0.1:{upstream_port}\n\
         [next:rust] serving {} route(s) directly: {}",
        owned.len(),
        if owned.is_empty() { "(none)".to_owned() } else { owned.join(", ") }
    );
    eprintln!("[next:rust] {posts} blog posts compiled in");

    loop {
        let (stream, _) = listener.accept().await?;
        // Without this, small responses sit in the kernel waiting for an ACK
        // that the peer is delaying — Nagle interacting with delayed ACK, worth
        // ~40ms per request. It only shows at low concurrency: under load there
        // is always more data queued, so the stall never happens. Node sets
        // this on every socket by default; hyper leaves it to the caller.
        let _ = stream.set_nodelay(true);
        let io = TokioIo::new(stream);
        tokio::spawn(async move {
            if let Err(e) = http1::Builder::new()
                .keep_alive(true)
                .serve_connection(io, service_fn(move |req| handle(up, req)))
                .await
            {
                // A client hanging up mid-response is normal, not an error worth
                // logging on every occurrence.
                let msg = e.to_string();
                if !msg.contains("connection reset") && !msg.contains("broken pipe") {
                    eprintln!("[next:rust] connection error: {e}");
                }
            }
        });
    }
}
