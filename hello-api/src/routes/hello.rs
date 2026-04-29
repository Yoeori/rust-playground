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
    let name = params
        .name
        .as_deref()
        .map(capitalize)
        .unwrap_or_else(|| "world".to_string());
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
