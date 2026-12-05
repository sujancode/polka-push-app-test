#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    use front::{App, Web};
    let settings = push_app_test::Settings::given();
    let agent = push_app_test::agent_of(&settings);
    if !settings.app {
        return agent.run();
    }
    let page = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("app");
    agent.front(Web::new().titled(settings.title()).page(page).app(App::new(settings.title()))).run()
}

#[cfg(target_arch = "wasm32")]
fn main() {}
