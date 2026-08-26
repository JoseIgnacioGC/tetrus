#[cfg(not(target_arch = "wasm32"))]
fn main() {
    ratatui::run(|terminal| {
        tetrus_wasm::tui::Game::new()
            .run(terminal)
            .expect("Error at some point, idk.");
    });
}

#[cfg(target_arch = "wasm32")]
fn main() {}
