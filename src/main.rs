use dioxus::prelude::*;

#[derive(Clone, )]
enum Route {

}


fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        div {
            div {
                "Liam Laidlaw",
            }
            div {
                nav {
                    a {  }
                }
            }
        }
    }
}
