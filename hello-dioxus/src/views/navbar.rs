use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn Navbar() -> Element {
    rsx! {
        nav {
            Link { to: Route::HelloLocal {}, "Hello (local)" }
            Link { to: Route::HelloApi {}, "Hello (api)" }
        }
        Outlet::<Route> {}
    }
}
