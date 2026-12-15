# Integrate Aikyatchi with Leptos

Add the Git dependency from [the README](../README.md) and keep the same Leptos 0.8 mode your app already uses. The crate defaults to forwarding no Leptos features, so a host's feature selection applies to its dependency too. When the host splits builds with feature flags, it can explicitly forward them.

```toml
[features]
ssr = ["leptos/ssr", "aikyatchi/ssr"]
hydrate = ["leptos/hydrate", "aikyatchi/hydrate"]
```

## Load the assets

Serve the two files under your preferred asset URLs with CSS and JavaScript MIME types. You can copy [the files](../assets/) at build time or serve the embedded `aikyatchi::STYLESHEET` and `aikyatchi::BROWSER_MODULE` constants. Use the assets from the same revision as the crate.

```html
<link rel="stylesheet" href="/assets/aikyatchi.css">
<script type="module" src="/assets/aikyatchi.js"></script>
```

Load the stylesheet before app-specific overrides. Add a `ThemeScope` or apply `class="ak-ui"` and `data-ak-theme="dark"` to an existing app root. See [theme tokens](themes.md) for palette overrides.

The browser module scans initial markup and enhances mounted components as they appear. It runs independently of WASM. On hydrated pages, import it after hydration has claimed the server markup. CSS and HTML alone provide the final counter value, static SVG, table disclosure, current-link states, and native form controls.

`SearchInput` can submit directly to the server. Its enhancement adds optional recent searches without requiring hydration. The carousel is a regular scrollable list before enhancement. Pie, line, and column charts render their SVG, legend, and optional data table in the response. Load the browser module for chart inspection and motion, search history, carousel buttons, and tooltips.

### Browser asset sizes

These are the complete [v0.1.0 assets](https://github.com/tensake/aikyatchi/tree/v0.1.0/assets), compressed separately with gzip at level 9.

| Asset | Original | Gzipped |
| --- | ---: | ---: |
| `aikyatchi.css` | 128.1 KiB | 21.9 KiB |
| `aikyatchi.js` (optional) | 118.6 KiB | 27.5 KiB |

Rendering just one component does not shrink these shared files. To keep a server-rendered page small, start with the stylesheet and add the module only on pages that need its interactions. These figures exclude your HTML, any Leptos WebAssembly bundle and the demo’s media files. They measure download size, not server memory.

## Shinchoku

- Use Leptos `ssr` and render with your existing page shell. Load the browser module once in the shell. Client-side Leptos event props require a hydrated build. The segmented picker and slider can submit native form values on SSR-only routes. Plain forms and links work in SSR-only routes.
- Adapt metric series into `ChartPoint` with ISO date keys. Keep unavailable days as `None`. Set the Y limits and unit for percentage or hourly charts. Map checkpoints into `ChartAnnotation` and use `LineCurve::Step` for checkpoint totals if appropriate.
- Render documentation with `<Markdown source=source />` inside the themed page shell. It provides escaped HTML, GitHub alerts, and Aikyatchi tables directly in the server response.
- Use `NavList` for the sidebar and `UnderlineNav` for learner reports. Provide actual URLs and derive `current` from the route.
- Use `ThemeId::SHINCHOKU` for the existing palette set. Parse persisted theme keys with `str::parse::<ThemeId>()`. The aliases `catppuccin` and `rose-pine` still parse. Use `form_value` to preserve the exact strings accepted by a legacy settings endpoint.

```rust
fn legacy_key(theme: ThemeId) -> &'static str {
    match theme {
        ThemeId::CatppuccinMocha => "catppuccin",
        ThemeId::RosePineMain => "rose-pine",
        _ => theme.key(),
    }
}

view! {
    <form method="post" action="/settings/appearance">
        <ThemeSelector selected=current_theme name="theme"
            themes=ThemeId::SHINCHOKU.to_vec() form_value=legacy_key />
        <Button kind=ButtonType::Submit>"Save appearance"</Button>
    </form>
}
```

For server-driven partial navigation, import `updateChart(existingFigure, nextFigure)` from the browser module. Pass the mounted line or column figure and the corresponding detached figure from a fresh render of the same chart type. The helper patches the fallback, axes, and legend in place and keeps the live plot, animation, and disclosure state. It returns `false` if the two figures are incompatible. Call it before morphing or replacing the surrounding markup, and preserve that figure in the outer update. A full document load plays the chart's entry animation.

## Miiru

- Use your existing Leptos `csr` setup. Feed the charts and counters with signals derived from application state. Aikyatchi needs no chart library or animation package.
- Show `ThemeId::MIIRU` for the four Catppuccin and three Rosé Pine palettes. Their canonical keys match Miiru's persisted theme IDs.
- Use `on_change=Callback::new(...)` to update the current theme signal and call your existing persistence method. If settings currently live in another theme enum, map between the two by their stored keys. Keep backend or Android UI theme plumbing in the host.

## Asset lifecycle

Keep the same chart or nav component mounted across reactive range or route changes. The library uses emitted HTML and geometry to enhance motion. Keep enhancement-owned descendants intact when integrating a DOM morphing library. Use app-owned classes for styling and selection. Pass a complete figure from the renderer to `updateChart`.
