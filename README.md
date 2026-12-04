# Aikyatchi

Aikyatchi is a Leptos 0.8 UI library for dashboards, learning trackers, and media apps. It brings the shared interface patterns from Shinchoku and Miiru into one crate.

- Multi-line and column charts with shared inspection, animated updates, and configurable legends and a draggable range overview
- Animated pie, donut, radar, and heatmap charts with keyboard inspection and data tables
- Compact event logs and counters with independently rolling digits
- Sidebar navigation with expandable trees, report links, and document outlines that track reading position
- Responsive tables and Markdown documentation with theme-aware GitHub alerts
- Segmented pickers, sliders, animated progress bars, and configurable loading spinners
- Buttons, links, checkboxes, sections, fields, badges, status messages, and layout styles
- Search with recent queries, scroll-snap carousels, and configurable tooltips
- A native theme selector with 13 palettes and live previews

## Use it in a Leptos app

```toml
[dependencies]
aikyatchi = { git = "https://github.com/kouzan-org/aikyatchi" }
```

Keep your app's existing Leptos feature selection. Aikyatchi also exposes matching `ssr`, `csr`, and `hydrate` features for forwarding from your app. Serve [aikyatchi.css](assets/aikyatchi.css) and [aikyatchi.js](assets/aikyatchi.js), and place your components inside `<ThemeScope>`. The Rust constants `STYLESHEET` and `BROWSER_MODULE` embed the same assets for servers that prefer to serve them directly.

```rust
use aikyatchi::{Button, Section, ThemeId, ThemeScope};
use leptos::prelude::*;

#[component]
fn Dashboard() -> impl IntoView {
    view! {
        <ThemeScope theme=ThemeId::CatppuccinMocha>
            <Section title="Dashboard">
                <Button>"Add session"</Button>
            </Section>
        </ThemeScope>
    }
}
```

## Demo

Install the WebAssembly target and the `wasm-bindgen-cli` version recorded in [Cargo.lock](Cargo.lock). The build script also uses Bash and Python 3.

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-bindgen-cli --version 0.2.130
./demo/build.sh
npx --yes serve demo/dist --listen tcp://127.0.0.1:8080
```

Open [the local demo](http://127.0.0.1:8080/). The left rail links to each component group. Use `./demo/build.sh --debug` for shorter build times during development.

## Documentation

- [Documentation index](docs/README.md)
- [Component reference](docs/components.md)
- [Style guide](docs/style-guide.md)
- [Themes and styling](docs/themes.md)
- [Shinchoku and Miiru integration](docs/integration.md)
- [Demo examples](docs/demo.md)
- [Agent and contributor guide](AGENTS.md)

Licensed under the [GNU General Public License, version 3](LICENSE).
