use crate::components::HelloForm;
use dioxus::prelude::*;

#[component]
pub fn HelloLocal() -> Element {
    let name = use_signal(|| String::new());

    let greeting = use_memo(move || {
        if name().is_empty() {
            "World".to_string()
        } else {
            name()
        }
    });

    rsx! {
        main {
            h1 { "Hello (local)" }
            HelloForm { name, greeting: "Hello, {greeting}!" }
        }
    }
}
