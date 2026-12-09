use axum::{Router, extract::{Path, Query}, routing::{get, post}, http::StatusCode, Json};
use std::collections::HashMap;
use tokio::net::TcpListener;
use serde::{ Serialize, Deserialize};

#[derive(Serialize, Clone, Debug)]
struct Task {
    id: u32,
    title: String,
    description: String,
    done: bool,
}

#[derive(Deserialize, Clone, Debug)]
struct CreateTask {
    title: String,
    description: String,
}

fn seed_tasks() -> Vec<Task> {
    vec![
        Task {id:1, title:"title1".to_string(), description:"description1".to_string(), done:false},
        Task {id:2, title:"title2".to_string(), description:"description2".to_string(), done:false},
        Task {id:3, title:"title3".to_string(), description:"description3".to_string(), done:false},
        Task {id:4, title:"title4".to_string(), description:"description4".to_string(), done:false},
        Task {id:5, title:"title5".to_string(), description:"description5".to_string(), done:false},
        Task {id:6, title:"title6".to_string(), description:"description6".to_string(), done:false},
    ]
}

#[tokio::main]
async fn main() {
    let app: Router = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/tasks", get(list_tasks))
        .route("/tasks", post(create_task))
        .route("/tasks/{id}", get(get_task_by_id));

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

async fn list_tasks(Query(params): Query<HashMap<String, String>>) -> Json<Vec<Task>> {
    let filter: String = params.get("done").map_or("everything".to_string(), |v| format!("done={}", v));
    println!("{}", filter);
    Json(seed_tasks())

}

async fn create_task() -> &'static str {
    "{\"status\": \"push some payload to create task\"}"
}

async fn get_task_by_id(Path(id): Path<u32>) -> (StatusCode, String) {
    (
        StatusCode::from_u16(200).unwrap(),
        format!("Fetch details of id, {}!", id),
    )
}
