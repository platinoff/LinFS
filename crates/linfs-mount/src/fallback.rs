use std::sync::Arc;

#[cfg(feature = "topcoat-ui")]
use std::future::Future;

use axum::{extract::Query, http::StatusCode, response::Json, routing::get, Router};
use serde::Deserialize;

#[derive(Deserialize)]
struct PathQuery {
    path: Option<String>,
}

/// Axum fallback server exposing `/api/fs/*` over 127.0.0.1:9998.
/// Used when WinFSP driver is absent — internal browser + Monaco editor consume it.
pub async fn serve(fs: Arc<dyn linfs_core::fs::FileSystem>, addr: &str) -> linfs_core::Result<()> {
    let app = Router::new()
        .route(
            "/api/fs/readdir",
            get({
                let fs = fs.clone();
                move |Query(q): Query<PathQuery>| {
                    let fs = fs.clone();
                    async move { handle_readdir(fs, q).await }
                }
            }),
        )
        .route(
            "/api/fs/stat",
            get({
                let fs = fs.clone();
                move |Query(q): Query<PathQuery>| {
                    let fs = fs.clone();
                    async move { handle_stat(fs, q).await }
                }
            }),
        )
        .route(
            "/",
            get(|| async { "LinFS fallback 9998 — /api/fs/readdir?path=/etc" }),
        );

    let listener = tokio::net::TcpListener::bind(addr).await.map_err(|e| {
        linfs_core::Error::Io(std::io::Error::new(
            std::io::ErrorKind::AddrInUse,
            format!("bind {addr}: {e}"),
        ))
    })?;
    #[cfg(feature = "topcoat-ui")]
    {
        topcoat::serve(listener, topcoat_router(app))
            .await
            .map_err(|e| linfs_core::Error::Io(std::io::Error::other(e)))?;
    }
    #[cfg(not(feature = "topcoat-ui"))]
    {
        axum::serve(listener, app)
            .await
            .map_err(|e| linfs_core::Error::Io(std::io::Error::other(e)))?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Topcoat UI shell (feature `topcoat-ui`, default on): serves the real page
// at / while the axum fallback API stays mounted inside via TowerRoute.
// ---------------------------------------------------------------------------

#[cfg(feature = "topcoat-ui")]
const UI_HTML: &str = include_str!("../../../ui/index.html");

/// Trusted raw HTML node: renders repo-owned markup verbatim.
/// Never pass user input through this (XSS).
#[cfg(feature = "topcoat-ui")]
struct RawHtml(String);

#[cfg(feature = "topcoat-ui")]
impl topcoat::view::NodeViewParts for RawHtml {
    fn into_view_parts(
        self,
        _cx: &topcoat::context::Cx,
        parts: &mut topcoat::view::PartsWriter<'_>,
    ) {
        parts.push_str_unescaped(&self.0);
    }
}

/// Splits the UI document into `<head>` inner and `<body>` inner content.
#[cfg(feature = "topcoat-ui")]
fn split_doc(html: &str) -> (&str, &str) {
    let head_open = html.find("<head>").map(|i| i + "<head>".len()).unwrap_or(0);
    let head_close = html.find("</head>").unwrap_or(html.len());
    let body_open = html
        .find("<body")
        .and_then(|i| html[i..].find('>').map(|j| i + j + 1))
        .unwrap_or(html.len());
    let body_close = html.find("</body>").unwrap_or(html.len());
    (&html[head_open..head_close], &html[body_open..body_close])
}

#[cfg(feature = "topcoat-ui")]
#[topcoat::router::page("/")]
async fn ui_page(cx: &topcoat::context::Cx) -> topcoat::Result<impl topcoat::view::View + '_> {
    let _ = cx;
    let (head, body) = split_doc(UI_HTML);
    Ok(topcoat::view::view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body>(RawHtml(body.to_string()))</body>
        </html>
    })
}

/// Topcoat outer router with the axum fallback app mounted inside.
#[cfg(feature = "topcoat-ui")]
fn topcoat_router(app: axum::Router) -> topcoat::router::Router {
    topcoat::router::Router::builder()
        .page(ui_page)
        .route(topcoat::router::tower::TowerRoute::any("/{*rest}", app))
        .build()
}

#[cfg(all(test, feature = "topcoat-ui"))]
mod tests {
    use super::*;
    use topcoat::router::{request::Request as TopcoatRequest, to_bytes, Body as TopcoatBody};

    #[test]
    fn split_index_document() {
        let (head, body) = split_doc(UI_HTML);
        assert!(head.contains("<title>"));
        assert!(!head.contains("<body"));
        assert!(body.contains("fileTable"));
        assert!(!body.contains("</body>"));
    }

    async fn topcoat_get(router: &topcoat::router::Router, uri: &str) -> (u16, String) {
        let resp = router
            .handle(
                TopcoatRequest::builder()
                    .uri(uri)
                    .body(TopcoatBody::empty())
                    .unwrap(),
            )
            .await;
        let status = resp.status().as_u16();
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    fn inner<'a>(html: &'a str, open: &str, close: &str) -> &'a str {
        let start = html.find(open).map(|i| i + open.len()).unwrap_or(0);
        let end = html.find(close).unwrap_or(html.len());
        &html[start..end]
    }

    #[tokio::test]
    async fn topcoat_page_matches_the_ui_document() {
        let router = topcoat_router(Router::new());
        let (status, body) = topcoat_get(&router, "/").await;
        assert_eq!(status, 200);
        let (head, ui_body) = split_doc(UI_HTML);
        assert_eq!(
            inner(&body, "<head>", "</head>"),
            head,
            "head content must match ui/index.html"
        );
        assert_eq!(
            inner(&body, "<body>", "</body>"),
            ui_body,
            "body content must match ui/index.html"
        );
        assert!(body.contains("<html lang=\"en\">"), "{body}");
    }

    #[tokio::test]
    async fn outer_router_passes_non_page_paths_to_axum() {
        let app = Router::new().route("/ping", get(|| async { "pong" }));
        let router = topcoat_router(app);
        let (status, body) = topcoat_get(&router, "/ping").await;
        assert_eq!(status, 200);
        assert_eq!(body, "pong", "axum route must pass through unchanged");
        let (status, _) = topcoat_get(&router, "/definitely-not-a-route").await;
        assert_eq!(status, 404, "unknown paths still fail closed in axum");
    }
}

async fn handle_readdir(
    fs: Arc<dyn linfs_core::fs::FileSystem>,
    q: PathQuery,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let path = q.path.unwrap_or_else(|| "/".to_string());
    // Resolve path via lookup chain: split and walk from root ino 2
    let ino = resolve_path(&fs, &path).map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;
    let entries = fs
        .readdir(ino)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let json_entries: Vec<serde_json::Value> = entries
        .into_iter()
        .map(|e| {
            serde_json::json!({
                "ino": e.ino,
                "name": String::from_utf8_lossy(&e.name).to_string(),
                "is_dir": e.is_dir
            })
        })
        .collect();
    Ok(Json(serde_json::json!({
        "path": path,
        "ino": ino,
        "entries": json_entries
    })))
}

async fn handle_stat(
    fs: Arc<dyn linfs_core::fs::FileSystem>,
    q: PathQuery,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let path = q.path.unwrap_or_else(|| "/".to_string());
    let ino = resolve_path(&fs, &path).map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;
    let attr = fs
        .getattr(ino)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(serde_json::json!({
        "path": path,
        "ino": attr.ino,
        "mode": format!("{:o}", attr.mode),
        "size": attr.size,
        "is_dir": attr.is_dir,
        "is_symlink": attr.is_symlink,
        "nlink": attr.nlink,
        "mtime": attr.mtime
    })))
}

fn resolve_path(fs: &Arc<dyn linfs_core::fs::FileSystem>, path: &str) -> linfs_core::Result<u64> {
    let mut ino = 2u64; // root
    if path == "/" || path.is_empty() {
        return Ok(ino);
    }
    for comp in path.split('/').filter(|s| !s.is_empty() && *s != ".") {
        if comp == ".." {
            // Clamp at root for MVP
            if ino != 2 {
                // Would read parent; for MVP stay at root
            }
            continue;
        }
        ino = fs.lookup(ino, comp.as_bytes())?;
    }
    Ok(ino)
}
