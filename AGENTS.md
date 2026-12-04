# Working on Aikyatchi

Aikyatchi provides shared UI for Leptos 0.8 apps. Shinchoku renders on the server and enhances HTML in the browser. Miiru renders with WebAssembly. Check both when changing component props, style hooks, or browser behavior.

## Aikyatchi style

Follow the [style guide](docs/style-guide.md) in the demo and consuming apps. Use borderless `Section` and card surfaces with a distinct theme background. Write explanatory notes with `Markdown` and `[!NOTE]`. Use the shared badges, form controls, charts, tables, navigation, and other primitives where they fit. Preserve component accessibility and theme behavior when customizing them.

## Find the right component

| Task | Use |
| --- | --- |
| Show a trend, daily deltas, or checkpoints | `LineChart`, `LineSeries`, `ColumnChart`, `ChartPoint`, `ChartAnnotation` and `ChartLegend` |
| Compare readings across several axes or a grid | `RadarChart` or `HeatmapChart` |
| Show a heading hierarchy and reading position | `DocumentationOutline` with heading IDs |
| Show shares of a total | `PieChart`, `PieSlice`, `PieOptions` |
| Search with recent queries | `SearchInput` |
| Browse a horizontal card shelf | `Carousel` |
| Show help on hover or focus | `Tooltip` |
| Render formatted documentation | `Markdown` with shared table and theme options |
| Show task completion or indeterminate activity | `ProgressBar` or `LoadingSpinner` |
| Choose a value from a short list or numeric range | `SegmentedPicker` and `Slider` |
| Show rows with consistent columns | `Table` with native header and body cells |
| Show recent events or sync history | `LogView` with `LogEntry` rows |
| Show a metric or a changing number | `Counter` with `CounterOptions` |
| Build a theme-aware media player | `MediaPlayer`, `PlayerTimeline`, `PlayerControlBar`, `PlayerVolumeControl`, `PlayerSettingsPopover`, `PlayerFeedback`, `PlayerActionPill`, `PlayerBarCustomizer` |
| Build primary navigation or report navigation | `NavList`, `NavTree`, or `UnderlineNav` with real links |
| Trigger an action or go to another page | `Button` or `Link` |
| Structure a report or form | `Section`, `Divider`, `Field`, `Checkbox`, `.ak-stack`, `.ak-cluster`, `.ak-grid` |
| Show a result, inline status, or empty list | `Badge`, `Notice`, `EmptyState` |
| Apply or choose a theme | `ThemeScope`, `ThemeSelector`, `ThemeId` |

Read [the component reference](docs/components.md) for inputs and defaults, [the integration guide](docs/integration.md) for app-specific behavior, and [the theme guide](docs/themes.md) for tokens.

## Repository map

- `src/lib.rs` exports the components, options, and embedded assets.
- `src/chart.rs` and `src/pie.rs` own chart layout, formatting, and SSR SVG and table output. `src/legend.rs` owns legend markup.
- `src/search.rs`, `src/carousel.rs`, and `src/tooltip.rs` define their public options and markup. Browser behavior lives in `assets/aikyatchi.js`.
- `src/counter.rs`, `src/navigation.rs`, `src/logs.rs`, `src/theme.rs`, `src/table.rs`, and `src/primitives.rs` own the remaining markup and public types.
- `assets/aikyatchi.css` holds the palettes, component styles, and motion preferences. Put reusable styles here and keep demo styles in `demo/demo.css`.
- `assets/aikyatchi.js` enhances existing markup and manages browser-side lifecycles. The Rust markup and the matching data attributes must evolve together.
- `src/progress.rs` owns the accessible progress and spinner markup and timing configuration.
- `src/player/` owns the media player container, segmented timeline scrubber, control bar, collapsible volume, settings popover, feedback overlay, floating action pill, and visual drag-and-drop bar customizer.
- `src/markdown.rs` parses and escapes Markdown before rendering. `src/picker.rs` and `src/slider.rs` use native form controls.
- `demo/src/examples.rs` contains runnable examples. `demo/src/main.rs` mounts the shell and wires route and theme state.

## Implementation conventions

- Accept Leptos signals for frequently changing inputs, with `#[prop(into)]` where it lets callers pass owned defaults or signals. Keep content, routing, navigation state, and persistence in the host app.
- Keep components usable with server-rendered HTML. Use native anchors, controls, forms, and landmarks. Display chart data and the final counter value in the rendered HTML.
- Use stable chart keys even when filtering, trimming or reordering points. Map missing readings to `None` and keep real zeroes. Keep the same chart instance mounted when changing ranges.
- Supply meaningful accessible labels. Preserve keyboard focus indicators, native `aria-current` and toggle states, and visible text alongside meaningful colors.
- Scope styles to `.ak-ui` and use `--ak-*` tokens. Expose a documented prop or custom property when an app needs variation.
- Respect reduced motion in CSS and browser animation. Update enhancement observers when an instance joins or leaves the document. Keep browser-owned nodes inside the dedicated enhancement containers.
- Keep the demo using exported components and realistic fixture data. When extending an API, update the documentation and the relevant demo example together.

## Verify changes

```sh
cargo fmt --all --check
cargo test --locked --features ssr
cargo check --locked --target wasm32-unknown-unknown --features hydrate
cargo check --locked --target wasm32-unknown-unknown -p aikyatchi-demo
node --check assets/aikyatchi.js
```

For UI changes, build the demo using the [demo guide](docs/demo.md). Test with keyboard, pointer and a narrow viewport. For motion changes, test reduced motion and rapid updates. For theme changes, check a light palette as well as a dark one. For SSR changes, verify the generated HTML and the native interaction before enabling the enhancer.
