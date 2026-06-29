//! Terminal UI module (requires 'tui' feature)

#[cfg(feature = "tui")]
pub mod app;

#[cfg(feature = "tui")]
pub use app::App;

#[cfg(not(feature = "tui"))]
/// TUI is not available without the 'tui' feature
pub fn tui_not_available() -> ! {
    panic!("TUI feature is not enabled. Recompile with --features tui");
}
