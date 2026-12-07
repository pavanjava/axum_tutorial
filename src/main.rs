use axum:: {routing::get, Router};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {

    let app: Router = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/tasks", get(list_tasks).post(create_task));

    let listener: TcpListener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("Server started at: http://localhost:3000/");

    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "Hello to Rust APIs"
}

async fn health() -> &'static str {
    "{\"status\": \"ok\"}"
}

async fn list_tasks() -> &'static str {

    "{\"status\": \"lis of tasks here\"}"
}

async fn create_task() -> &'static str {
    "{\"status\": \"push some payload to create task\"}"
}