mod api;
mod app;
mod components;
mod map;

fn main() {
    leptos::mount::mount_to_body(app::App);
}
