use crate::components::HelloForm;
use dioxus::prelude::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct ApiResponse {
    message: String,
}

#[component]
pub fn HelloApi() -> Element {
    let name = use_signal(|| String::new());

    let response = use_resource(move || async move {
        let query = name();
        reqwest::Client::new()
            .get("http://0.0.0.0:3000")
            .query(&[("name", &query)])
            .send()
            .await
            .ok()?
            .json::<ApiResponse>()
            .await
            .ok()
            .map(|r| r.message)
    });

    let greeting = use_memo(move || match response() {
        None => "Loading...".to_string(),
        Some(None) => "Failed to fetch greeting".to_string(),
        Some(Some(msg)) => msg,
    });

    rsx! {
        main {
            h1 { "Hello (api)" }
            HelloForm { name, greeting }
        }
    }
}
