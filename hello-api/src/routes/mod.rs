mod hello;

use axum::{Router, routing::get};

pub fn router() -> Router {
    Router::new().route("/", get(hello::hello))
}
