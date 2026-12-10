# Axum: the Rust web framework

Axum is an open-source library for building web servers and APIs in Rust. It's maintained by the Tokio project.

## Main features

- **Built on Tokio, Hyper and Tower.** Tokio provides the async runtime and Hyper handles HTTP. Tower provides middleware, so you can reuse the large set of existing Tower components for timeouts, compression, tracing and authentication.
- **Extractors.** Handlers are plain async functions. You list what you need in the function's arguments, such as `Path<u32>`, `Json<MyStruct>`, `Query<...>` or `State<AppState>`, and Axum pulls those values out of the request for you. The checks happen at compile time.
- **No reliance on macros.** Routing uses ordinary method calls like `Router::new().route("/users", get(list_users))`. Many people find that easier to read and debug than frameworks that depend on attribute macros.

## Setup

```toml
# Cargo.toml
[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
```

## Minimal example

```rust
use axum::{routing::get, Router};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(|| async { "Hello, world!" }));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

## A slightly bigger example

This example has path parameters, JSON in and out, and shared state.

```rust
use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Clone, Serialize, Deserialize)]
struct User {
    id: u32,
    name: String,
}

#[derive(Clone, Default)]
struct AppState {
    users: Arc<Mutex<Vec<User>>>,
}

async fn list_users(State(state): State<AppState>) -> Json<Vec<User>> {
    Json(state.users.lock().unwrap().clone())
}

async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<u32>,
) -> Option<Json<User>> {
    state.users.lock().unwrap().iter().find(|u| u.id == id).cloned().map(Json)
}

async fn create_user(
    State(state): State<AppState>,
    Json(user): Json<User>,
) -> Json<User> {
    state.users.lock().unwrap().push(user.clone());
    Json(user)
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/users", get(list_users).post(create_user))
        .route("/users/{id}", get(get_user))
        .with_state(AppState::default());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

> Note: Axum 0.8 writes path parameters as `/{id}`. Older versions (0.7 and earlier) use `/:id`.

## Middleware

Because Axum uses Tower, you add middleware as layers. Here's an example using `tower-http`:

```rust
use tower_http::{trace::TraceLayer, cors::CorsLayer};

let app = Router::new()
    .route("/", get(handler))
    .layer(TraceLayer::new_for_http())
    .layer(CorsLayer::permissive());
```

## Where it fits

| Framework | Notes |
|-----------|-------|
| **Axum** | Tokio team, Tower ecosystem, minimal macros |
| **Actix Web** | Mature, very fast, has its own actor-based runtime heritage |
| **Rocket** | Ergonomic, macro-heavy, batteries included |

Axum is now one of the most popular choices for new Rust web projects.
