#![recursion_limit = "256"]

//! Composable Leptos 0.8 components with scoped styles and optional browser enhancement.
//!
//! Load [`STYLESHEET`] once and wrap your UI in [`ThemeScope`] or use
//! `class="ak-ui"` on an existing element. Load [`BROWSER_MODULE`] with
//! `<script type="module" src="…">` for chart, counter and navigation motion.

mod chart;
mod counter;
mod logs;
mod markdown;
mod navigation;
mod picker;
mod player;
mod primitives;
mod progress;
mod slider;
mod table;
mod theme;

pub use chart::*;
pub use counter::*;
pub use logs::*;
pub use markdown::*;
pub use navigation::*;
pub use picker::*;
pub use player::*;
pub use primitives::*;
pub use progress::*;
pub use slider::*;
pub use table::*;
pub use theme::*;

/// Contents of the scoped component stylesheet. Can also be served as a static file.
pub const STYLESHEET: &str = include_str!("../assets/aikyatchi.css");

/// Contents of the optional progressive-enhancement ES module.
pub const BROWSER_MODULE: &str = include_str!("../assets/aikyatchi.js");
