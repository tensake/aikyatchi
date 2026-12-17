<p align="center">
  <img src="docs/images/starcut-readme.png" width="84" height="84" alt="Aikyatchi Starcut logo">
</p>
<h1 align="center">Aikyatchi</h1>
<p align="center">
  <strong>An eye-catching Leptos component library</strong><br>
  Charts, media controls and everyday UI for Leptos 0.8.
</p>
<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="docs/components.md">Components</a> ·
  <a href="docs/themes.md">Themes</a> ·
  <a href="docs/demo.md">Run the demo</a> ·
  <a href="docs/integration.md">Integration</a>
</p>

<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="docs/images/showcase.gif">
  <img src="docs/images/showcase.png" width="100%" alt="Aikyatchi’s demo switches from 14 to 30 days of study, inspects a point on the line chart, then opens the donut and radar charts.">
</picture>

Switch from two weeks to a month. The chart redraws, the counter rolls
to the new total and the data table updates. All three follow the same
Leptos signal. [See the example](demo/src/examples.rs#L24-L108).

- **[Dashboards](docs/components.md#charts)** · Plot trends and forecasts,
  inspect a heatmap or compare series on a radar chart.
- **[Media players](docs/components.md#media-player)** · Combine a segmented
  timeline, volume controls and a transcript sidebar. Let listeners
  rearrange the controls.
- **[Everyday UI](docs/components.md#primitives)** · Build forms, navigation,
  search and activity logs with [13 scoped themes](docs/themes.md#palette-keys).

## Quick start

Add Aikyatchi to an existing Leptos 0.8 app. Keep your app’s `ssr`, `csr`
or `hydrate` feature selection.

```toml
[dependencies]
aikyatchi = { git = "https://github.com/tensake/aikyatchi", tag = "v0.1.0" }
```

Serve `aikyatchi::STYLESHEET` as CSS at `/assets/aikyatchi.css` or copy
[the file](https://github.com/tensake/aikyatchi/blob/v0.1.0/assets/aikyatchi.css)
into your static assets. Load it once in your page head:

```html
<link rel="stylesheet" href="/assets/aikyatchi.css">
```

Wrap a component or a whole page in `ThemeScope`:

```rust
use aikyatchi::{ChartPoint, LineChart, Section, ThemeId, ThemeScope};
use leptos::prelude::*;

#[component]
fn ReadingChart() -> impl IntoView {
    let points = vec![
        ChartPoint::new("mon", "Mon", 24.0),
        ChartPoint::new("tue", "Tue", 16.0),
        ChartPoint::new("wed", "Wed", 42.0),
    ];

    view! {
        <ThemeScope theme=ThemeId::CatppuccinMocha>
            <Section title="Reading this week">
                <LineChart label="Minutes read per day" points=points />
            </Section>
        </ThemeScope>
    }
}
```

The server-rendered chart needs no JavaScript. Add the
[optional browser module](docs/integration.md#load-the-assets) for tooltips,
keyboard inspection and animated updates without WebAssembly.
On hydrated pages, load it after hydration. [Compare asset sizes](docs/integration.md#browser-asset-sizes).

---

[Documentation](docs/README.md) · [Style guide](docs/style-guide.md) ·
[Contributing](AGENTS.md) · [GPL-3.0-only](LICENSE)
