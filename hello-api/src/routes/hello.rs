use axum::{Json, extract::Query};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub(super) struct HelloParams {
    name: Option<String>,
}

#[derive(Serialize)]
pub(super) struct HelloResponse {
    message: String,
}

pub async fn hello(Query(params): Query<HelloParams>) -> Json<HelloResponse> {
    // Simulate a slow api
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;

    let name = params
        .name
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(capitalize)
        .unwrap_or_else(|| "World".to_string());
    Json(HelloResponse {
        message: format!("Hello, {name}!"),
    })
}

fn capitalize(s: &str) -> String {
    s.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().chain(chars).collect::<String>(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
