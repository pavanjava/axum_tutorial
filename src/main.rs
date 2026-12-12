use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use tokio::net::TcpListener;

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

type Db = Arc<Mutex<Vec<Task>>>;

fn seed_tasks() -> Vec<Task> {
    vec![
        Task {
            id: 1,
            title: "title1".to_string(),
            description: "description1".to_string(),
            done: false,
        },
        Task {
            id: 2,
            title: "title2".to_string(),
            description: "description2".to_string(),
            done: false,
        },
        Task {
            id: 3,
            title: "title3".to_string(),
            description: "description3".to_string(),
            done: false,
        },
        Task {
            id: 4,
            title: "title4".to_string(),
            description: "description4".to_string(),
            done: false,
        },
        Task {
            id: 5,
            title: "title5".to_string(),
            description: "description5".to_string(),
            done: false,
        },
        Task {
            id: 6,
            title: "title6".to_string(),
            description: "description6".to_string(),
            done: false,
        },
    ]
}

#[tokio::main]
async fn main() {
    let db: Db = Arc::new(Mutex::new(seed_tasks()));

    let app: Router = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/tasks", get(list_tasks))
        .route("/tasks", post(create_task))
        .route("/tasks/{id}", get(get_task_by_id))
        .with_state(db);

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

async fn list_tasks(
    State(db): State<Db>,
    Query(params): Query<HashMap<String, String>>,
) -> Json<Vec<Task>> {
    let filter: String = params
        .get("done")
        .map_or("everything".to_string(), |v| format!("done={}", v));
    println!("{}", filter);
    let tasks = db.lock().unwrap().clone();
    Json(tasks)
}

async fn create_task(
    State(db): State<Db>,
    Json(payload): Json<CreateTask>
) -> (StatusCode, Json<Task>) {
    let mut tasks = db.lock().unwrap();
    let next_id = tasks.len() as u32 + 1;
    let task = Task {
        id: next_id,
        title: payload.title,
        description: payload.description,
        done: false,
    };
    tasks.push(task.clone());
    (StatusCode::CREATED, Json(task))
}

async fn get_task_by_id(
    State(db): State<Db>,
    Path(id): Path<u32>
) -> Result<Json<Task>, StatusCode> {
    let tasks: Vec<Task> = db.lock().unwrap().clone();
    tasks
        .into_iter()
        .find(|task| task.id == id)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}
