//! Inline and block closure handlers in `routes!` with `Context` and captured state,
//! exercised over real HTTP against a booted `doido` server.

use crate::common::http;
use crate::common::{AppHarness, BaseProfile};
use serde_json::json;
use std::fs;
use std::path::Path;

fn wire_closure_routes(app: &Path) {
    fs::write(
        app.join("config/routes.rs"),
        r#"use crate::controllers::HelloController;
use doido::controller::axum::http::HeaderMap;
use doido::controller::axum::Router;
use doido::controller::{routes, Context};
use serde_json::{json, Value};
use std::sync::Arc;

pub fn router() -> Router {
    let tag = Arc::new(String::from("closure-e2e"));

    routes! {
        root!(HelloController::index),
        get!("/closures/items/{id}", |ctx: Context| async move {
            let id = ctx.param("id").unwrap_or_default().to_string();
            let q = ctx
                .query_params()
                .get("q")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let db_ok = ctx.db().ping().await.is_ok();
            ctx.json(json!({
                "id": id,
                "q": q,
                "db_ok": db_ok,
            }))
        }),
        post!("/closures/echo/{id}", {
            let tag = tag.clone();
            move |headers: HeaderMap, mut ctx: Context| {
                let tag = tag.clone();
                async move {
                    let id = ctx.param("id").unwrap_or_default().to_string();
                    let content_type = headers
                        .get("content-type")
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("")
                        .to_string();
                    let payload: Value = ctx.body_json().await.unwrap_or(Value::Null);
                    ctx.json(json!({
                        "tag": tag.as_str(),
                        "id": id,
                        "content_type": content_type,
                        "payload": payload,
                    }))
                }
            }
        }),
    }
}
"#,
    )
    .expect("write config/routes.rs");
}

#[test]
#[ignore = "slow: release e2e — run via `make release-e2e`"]
fn closure_routes_with_context_and_state_over_http() {
    let h = AppHarness::new("closure_routes", BaseProfile::Default);
    wire_closure_routes(&h.app);

    h.run_with_db(
        |_| {},
        |app| {
            let item = http::get_json(&format!("{}/closures/items/42?q=rust", app.base_url));
            assert_eq!(item["id"], "42");
            assert_eq!(item["q"], "rust");
            assert_eq!(item["db_ok"], true);

            let echoed = http::post_json(
                &format!("{}/closures/echo/99", app.base_url),
                json!({ "name": "widget" }),
            );
            assert_eq!(echoed["tag"], "closure-e2e");
            assert_eq!(echoed["id"], "99");
            assert!(
                echoed["content_type"]
                    .as_str()
                    .unwrap_or("")
                    .contains("application/json"),
                "expected application/json content-type, got: {echoed}"
            );
            assert_eq!(echoed["payload"]["name"], "widget");
        },
    );
}
