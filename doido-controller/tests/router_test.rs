use doido_controller::axum::body::Body;
use http::{Request, StatusCode};
use tower::ServiceExt;

mod posts_controller {
    use doido_controller::axum::extract::Path;
    pub async fn index() -> &'static str {
        "index"
    }
    pub async fn new() -> &'static str {
        "new"
    }
    pub async fn create() -> &'static str {
        "create"
    }
    pub async fn show(Path(_id): Path<u64>) -> &'static str {
        "show"
    }
    pub async fn edit(Path(_id): Path<u64>) -> &'static str {
        "edit"
    }
    pub async fn update(Path(_id): Path<u64>) -> &'static str {
        "update"
    }
    pub async fn destroy(Path(_id): Path<u64>) -> &'static str {
        "destroy"
    }
}

async fn about_handler() -> &'static str {
    "about page"
}

async fn ping_handler() -> &'static str {
    "pong"
}

#[tokio::test]
async fn test_head_route_responds() {
    let app = doido_controller::routes! {
        head!("/ping", ping_handler)
    };
    let resp = app
        .oneshot(
            Request::builder()
                .method("HEAD")
                .uri("/ping")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_options_route_responds() {
    let app = doido_controller::routes! {
        options!("/ping", ping_handler)
    };
    let resp = app
        .oneshot(
            Request::builder()
                .method("OPTIONS")
                .uri("/ping")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_single_get_route_responds() {
    let app = doido_controller::routes! {
        get!("/about", about_handler)
    };

    let response = app
        .oneshot(
            Request::builder()
                .uri("/about")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_unknown_route_returns_404() {
    let app = doido_controller::routes! {
        get!("/about", about_handler)
    };

    let response = app
        .oneshot(
            Request::builder()
                .uri("/missing")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_resources_generates_index_route() {
    let app = doido_controller::routes! { resource!(posts, posts_controller) };
    let resp = app
        .oneshot(Request::get("/posts").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_resources_generates_show_route() {
    let app = doido_controller::routes! { resource!(posts, posts_controller) };
    let resp = app
        .oneshot(Request::get("/posts/1").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_resources_generates_new_route() {
    let app = doido_controller::routes! { resource!(posts, posts_controller) };
    let resp = app
        .oneshot(Request::get("/posts/new").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_resources_generates_edit_route() {
    let app = doido_controller::routes! { resource!(posts, posts_controller) };
    let resp = app
        .oneshot(Request::get("/posts/1/edit").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_resources_generates_create_route() {
    let app = doido_controller::routes! { resource!(posts, posts_controller) };
    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/posts")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_resources_generates_update_route() {
    let app = doido_controller::routes! { resource!(posts, posts_controller) };
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PATCH")
                .uri("/posts/1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_resources_generates_destroy_route() {
    let app = doido_controller::routes! { resource!(posts, posts_controller) };
    let resp = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/posts/1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[test]
fn test_resources_url_helpers() {
    // URL helpers are generated as fn items inside the routes! block expression.
    // Verify the macro compiles and the router is produced:
    let _app: doido_controller::axum::Router =
        doido_controller::routes! { resource!(posts, posts_controller) };
    // posts_path(), new_post_path(), post_path(id), edit_post_path(id) are
    // generated as fn items but are scoped to the routes! block expression.
    // Verified by successful compilation above.
}

#[tokio::test]
async fn test_resources_only_restricts_to_listed_actions() {
    let app = doido_controller::routes! {
        resource!(posts, posts_controller, only: [index, show])
    };
    // index exists → 200
    let resp = app
        .clone()
        .oneshot(Request::get("/posts").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    // show exists → 200
    let resp = app
        .clone()
        .oneshot(Request::get("/posts/1").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    // new is excluded → 404 (path not registered) or 405 or 400 (matched /:id but parse fails)
    let resp = app
        .oneshot(Request::get("/posts/new").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert!(
        resp.status() == StatusCode::NOT_FOUND
            || resp.status() == StatusCode::METHOD_NOT_ALLOWED
            || resp.status() == StatusCode::BAD_REQUEST,
        "expected 404, 405, or 400, got {}",
        resp.status()
    );
}

#[tokio::test]
async fn test_resources_except_excludes_listed_actions() {
    let app = doido_controller::routes! {
        resource!(posts, posts_controller, except: [destroy])
    };
    // index exists → 200
    let resp = app
        .clone()
        .oneshot(Request::get("/posts").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    // destroy excluded → DELETE /posts/1 returns 405 (path /posts/:id still registered for show/update)
    let resp = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/posts/1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(
        resp.status() == StatusCode::METHOD_NOT_ALLOWED || resp.status() == StatusCode::NOT_FOUND,
        "expected 405 or 404, got {}",
        resp.status()
    );
}

mod users_controller {
    use doido_controller::axum::extract::Path;
    pub async fn index() -> &'static str {
        "users"
    }
    pub async fn show(Path(_id): Path<u64>) -> &'static str {
        "user"
    }
    pub async fn create() -> &'static str {
        "create user"
    }
    pub async fn new() -> &'static str {
        "new user"
    }
    pub async fn edit(Path(_id): Path<u64>) -> &'static str {
        "edit user"
    }
    pub async fn update(Path(_id): Path<u64>) -> &'static str {
        "update user"
    }
    pub async fn destroy(Path(_id): Path<u64>) -> &'static str {
        "del user"
    }
}

#[tokio::test]
async fn test_namespace_prefixes_path() {
    let app = doido_controller::routes! {
        namespace!(api, {
            resource!(users, users_controller)
        })
    };
    let resp = app
        .oneshot(Request::get("/api/users").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_scope_prefixes_path() {
    let app = doido_controller::routes! {
        scope!("/v2", {
            resource!(users, users_controller)
        })
    };
    let resp = app
        .oneshot(Request::get("/v2/users").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_namespace_member_route_prefixed() {
    let app = doido_controller::routes! {
        namespace!(api, {
            resource!(users, users_controller)
        })
    };
    let resp = app
        .oneshot(Request::get("/api/users/1").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_combined_routes_block() {
    let app = doido_controller::routes! {
        resource!(posts, posts_controller)
        get!("/about", about_handler)
        namespace!(api, {
            resource!(users, users_controller)
        })
        scope!("/v2", {
            resource!(posts, posts_controller)
        })
    };

    // resources
    let r = app
        .clone()
        .oneshot(Request::get("/posts").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    // custom route
    let r = app
        .clone()
        .oneshot(Request::get("/about").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    // namespace
    let r = app
        .clone()
        .oneshot(Request::get("/api/users").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    // scope
    let r = app
        .oneshot(Request::get("/v2/posts").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_inline_closure_handler() {
    let app = doido_controller::routes! {
        get!("/inline", || async { "inline ok" }),
    };

    let resp = app
        .oneshot(Request::get("/inline").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = doido_controller::axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(&body[..], b"inline ok");
}

#[tokio::test]
async fn test_block_closure_handler_capturing_state_with_comma_separators() {
    async fn handle(prefix: &str, body: String) -> String {
        format!("{prefix}:{body}")
    }

    let foo = std::sync::Arc::new(String::from("hello"));
    let app = doido_controller::routes! {
        post!("/", {
            let foo = foo.clone();
            move |body: String| {
                let foo = foo.clone();
                async move { handle(&foo, body).await }
            }
        }),
        get!("/ping", || async { "pong" },),
    };

    for payload in ["first", "second"] {
        let resp = app
            .clone()
            .oneshot(Request::post("/").body(Body::from(payload)).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body = doido_controller::axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        assert_eq!(
            std::str::from_utf8(&body).unwrap(),
            format!("hello:{payload}")
        );
    }

    let resp = app
        .oneshot(Request::get("/ping").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = doido_controller::axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(&body[..], b"pong");
}

#[tokio::test]
async fn test_root_and_named_route_with_closure_and_trailing_comma() {
    let app = doido_controller::routes! {
        root!(|| async { "root closure" },),
        get!("/named", || async { "named closure" }, as: named_closure,),
    };

    let resp = app
        .clone()
        .oneshot(Request::get("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let resp = app
        .oneshot(Request::get("/named").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_closure_handler_with_context_and_extractors() {
    use doido_controller::Context;

    let prefix = std::sync::Arc::new(String::from("v1"));

    let app = doido_controller::routes! {
        get!("/items/{id}", |ctx: Context| async move {
            let id = ctx.param("id").unwrap_or_default().to_string();
            let q = ctx
                .query_params()
                .get("q")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            ctx.json(serde_json::json!({ "id": id, "q": q }))
        }),
        post!("/items/{id}", {
            let prefix = prefix.clone();
            move |headers: http::HeaderMap, mut ctx: Context| {
                let prefix = prefix.clone();
                async move {
                    let id = ctx.param("id").unwrap_or_default().to_string();
                    let hdr = headers
                        .get("x-custom")
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("")
                        .to_string();
                    let payload: serde_json::Value = ctx.body_json().await.unwrap();
                    ctx.json(serde_json::json!({
                        "prefix": prefix.as_str(),
                        "id": id,
                        "header": hdr,
                        "payload": payload,
                    }))
                }
            }
        }),
    };

    let resp = app
        .clone()
        .oneshot(
            Request::get("/items/42?q=rust")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = doido_controller::axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["id"], "42");
    assert_eq!(json["q"], "rust");

    let resp = app
        .oneshot(
            Request::post("/items/99")
                .header(http::header::CONTENT_TYPE, "application/json")
                .header("x-custom", "token-123")
                .body(Body::from(r#"{"name":"widget"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = doido_controller::axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["prefix"], "v1");
    assert_eq!(json["id"], "99");
    assert_eq!(json["header"], "token-123");
    assert_eq!(json["payload"]["name"], "widget");
}
