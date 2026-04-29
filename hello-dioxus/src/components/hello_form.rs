use dioxus::prelude::*;

#[component]
pub fn HelloForm(mut name: Signal<String>, greeting: String) -> Element {
    rsx! {
        form {
            input {
                value: "{name}",
                placeholder: "Enter your name",
                oninput: move |e| *name.write() = e.value(),
            }
            p { "{greeting}" }
        }
    }
}
