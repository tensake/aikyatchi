# Themes and styling

`ThemeScope` sets the stylesheet scope and applies the current `ThemeId`. A static ID is sufficient for server routes. Supply a signal for live changes in a client or hydrated app. You can scope different parts of the same document independently.

```rust
let theme = RwSignal::new(ThemeId::System);
view! {
    <ThemeScope theme=theme>
        <ThemeSelector name="appearance" selected=theme
            on_change=Callback::new(move |choice: ThemeId| theme.set(choice)) />
    </ThemeScope>
}
```

## Palette keys

| Family | Canonical keys |
| --- | --- |
| Essentials | `dark`, `light`, `system`, `github`, `tokyo-night`, `gruvbox` |
| Catppuccin | `catppuccin-mocha`, `catppuccin-macchiato`, `catppuccin-frappe`, `catppuccin-latte` |
| Rosé Pine | `rose-pine-main`, `rose-pine-moon`, `rose-pine-dawn` |

The default is `dark`. System follows `prefers-color-scheme` through CSS. Get a key with `ThemeId::key()` or parse an existing string with `str::parse::<ThemeId>()`. The aliases `catppuccin` and `rose-pine` resolve to Mocha and Main.

The Catppuccin and Rosé Pine foreground tokens for filled primary buttons use an appropriate background color from the palette. Light themes use contrast-adjusted accents where necessary. A button is still a native button and exposes its disabled, pressed, and focus states.

## Theme selector

`ThemeSelector` requires a radio group `name` and `selected` value or signal. Each selector on the same form needs a distinct name. The `label` defaults to “Theme”. Use `description` for additional context.

- `themes` defaults to all 13 themes in display order. Use `ThemeId::MIIRU`, `ThemeId::SHINCHOKU`, or a vector of selected IDs to limit and reorder the choices.
- `preview` defaults to `ThemePreview::LayoutAndSwatches`. Use `Layout`, `Swatches`, or `None` for smaller cards.
- The optional `on_change` callback receives the chosen ID. The app updates `selected` and owns persistence.
- The optional `form_value` maps a theme to a submitted form value. By default, radios submit their canonical keys. Use ordinary form submission on a server-rendered page.

Each card uses the shared square tick indicator over a native radio so browser keyboard selection works. The preview is decorative and the theme's label and mode remain available as text.

## CSS tokens

Override tokens in your app stylesheet after the Aikyatchi stylesheet. Give custom scopes sufficient selector specificity to override the selected palette. Use a CSS class per component instance for individual overrides.

| Tokens | Purpose |
| --- | --- |
| `--ak-bg`, `--ak-surface`, `--ak-subtle`, `--ak-border` | App canvas, card surface, secondary surface, and borders |
| `--ak-text`, `--ak-muted` | Regular text and secondary text |
| `--ak-accent`, `--ak-secondary`, `--ak-on-accent`, `--ak-accent-soft` | Main and secondary accents, text on filled accents, and selection backgrounds |
| `--ak-success`, `--ak-warning`, `--ak-danger` | Status colors |
| `--ak-focus`, `--ak-radius`, `--ak-space` | Focus ring, corner radius, spacing |
| `--ak-font`, `--ak-mono` | Base and monospace font stacks |
| `--ak-section-padding`, `--ak-theme-card-min`, `--ak-grid-min` | Optional overrides for card padding and responsive minimum widths |

For a single table, set `--ak-table-header-background`, `--ak-table-header-foreground`, or `--ak-table-row-hover` on an app class passed to `Table`. Use `--ak-check-size` and `--ak-check-radius` to style the square controls. Use `--ak-chart-zero` for the graph baseline color and `--ak-chart-marker-size` for the round hover dot and checkpoint diamond.

Chart series and annotation colors, height, and motion times are configured in Rust. To style a single graph with a custom token, set `ChartOptions.color` to a value like `var(--app-immersion)` and define that token on the host scope.

## Layout and form classes

| Class | Use |
| --- | --- |
| `.ak-stack` | Vertical layout with a consistent gap |
| `.ak-cluster` | Wrapping action row |
| `.ak-grid` | Responsive grid of panels |
| `.ak-input` | Styled native text input, select, or text area |
| `.ak-table-wrap`, `.ak-table` | Scrollable table wrapper and basic table styles. The `Table` component provides configurable headers, density, borders, and sticky cells. |
| `.ak-visually-hidden` | Text available to assistive technology |

Use logical spacing and native semantics in app layouts. The stylesheet includes focus-visible states and adapts spatial motion to the system preference.

## Picker, slider, and Markdown tokens

Set these properties on a class passed to the component or on a surrounding theme scope.

| Tokens | Effect |
| --- | --- |
| `--ak-nav-selected-background` | Sidebar selected pill. |
| `--ak-picker-radius` | Outer and segment corner radius. Use `PickerItem.color` to tint the follower over a specific choice. |
| `--ak-picker-selected-color` | Selected picker label color for the group. `PickerItem.selected_color` takes priority for one option. |
| `--ak-slider-track`, `--ak-slider-thumb` | Track and thumb colors |
| `--ak-slider-track-size`, `--ak-slider-thumb-size` | Track thickness and thumb diameter |
| `--ak-slider-track-radius`, `--ak-slider-thumb-radius` | Track and thumb roundness |
| `--ak-quote-line`, `--ak-quote-line-width`, `--ak-quote-radius` | Neutral quote rail color, width, and roundness |
| `--ak-quote-padding`, `--ak-quote-inset`, `--ak-quote-background`, `--ak-quote-text` | Quote spacing, surface, and text |
| `--ak-alert-note`, `--ak-alert-tip`, `--ak-alert-important`, `--ak-alert-warning`, `--ak-alert-caution` | Alert colors. Defaults use the current theme’s accent, success, secondary, warning, and danger tokens. |
| `--ak-alert-icon-size` | Icon width. Icons preserve a square aspect ratio. |
| `--ak-alert-note-icon`, `--ak-alert-tip-icon`, `--ak-alert-important-icon`, `--ak-alert-warning-icon`, `--ak-alert-caution-icon` | CSS mask images for alert icons. Supply an SVG URL with `url(...)`. Icons inherit the alert color. |

```css
.docs-markdown {
  --ak-alert-tip-icon: url("/assets/icons/tip.svg");
  --ak-alert-icon-size: 1.1em;
}
```

## Progress and loading tokens

| Tokens | Effect |
| --- | --- |
| `--ak-control-track` | Shared neutral track color for sliders, progress bars, and spinners. |
| `--ak-progress-track`, `--ak-progress-fill` | Progress bar track and fill colors. The fill defaults to the theme accent. |
| `--ak-progress-height`, `--ak-progress-radius`, `--ak-progress-easing` | Progress track thickness, roundness, and transition easing. |
| `--ak-spinner-track`, `--ak-spinner-color`, `--ak-spinner-size` | Spinner track color, arc color, and diameter. The arc defaults to the theme accent. |

Set the tokens on a class passed to an individual component or on an ancestor to customize a group. Timing and SVG geometry are configured in the [component options](components.md#loading-spinner).


## Media player tokens

| Tokens | Effect |
| --- | --- |
| `--ak-player-aspect`, `--ak-player-radius` | Aspect ratio (defaults to `16 / 9`) and outer corner radius of `MediaPlayer`. |
| `--ak-player-surface`, `--ak-player-border`, `--ak-player-shadow` | Surface fill, border, and shadow shared by the floating control dock, preview card, settings popover, and action pill. |
| `--ak-player-dock-inset` | Inset margin around the bottom control dock. |
| `--ak-player-track-height`, `--ak-player-segment-gap`, `--ak-player-thumb-size` | Segmented timeline track thickness, gap between chapters, and resting thumb diameter. |

## Sections, charts, and interactive components

Set these custom properties on the component class or a themed ancestor.

| Component | Properties |
| --- | --- |
| `Section` | `--ak-section-bg`, `--ak-section-padding` |
| `LineChart` | `--ak-chart-fill-opacity`, `--ak-chart-fill-gradient`. Extra series can override these with `fill_opacity` and `fill_gradient`. |
| `Badge` | `--ak-badge-color`, `--ak-badge-bg`, `--ak-badge-border`, `--ak-badge-radius`, `--ak-badge-weight`, `--ak-badge-padding` |
| `ChartLegend` | `--ak-legend-align`, `--ak-legend-text`, `--ak-legend-symbol-size`, `--ak-legend-item-gap`, `--ak-legend-duration`, `--ak-legend-gap` around the plot |
| `SearchInput` | `--ak-search-color`, `--ak-search-bg`, `--ak-search-active-bg`, `--ak-search-focus-bg`, `--ak-search-border`, `--ak-search-active-border`, `--ak-search-radius`, `--ak-search-history-height` |
| `Carousel` | `--ak-carousel-arrow-size` and the `.ak-carousel-arrow`, `.ak-carousel-track` class hooks |
| `Tooltip` and chart/player tooltip surfaces | `--ak-tooltip-bg`, `--ak-tooltip-color`, `--ak-tooltip-radius`, `--ak-tooltip-padding`, `--ak-tooltip-size`, `--ak-tooltip-weight`, `--ak-tooltip-shadow`, `--ak-tooltip-max-width` for floating surfaces |


| Component | Additional CSS hooks |
| --- | --- |
| `NavTree`, `DocumentationOutline` | `--ak-tree-indent`, `--ak-tree-gap`, `--ak-tree-rail`, `--ak-tree-active-rail`, `--ak-tree-duration` |
| Chart range overview | `--ak-chart-range-height`. The overview and handles inherit the chart color. |
| `RadarChart` | `--ak-radar-label-size`. Use `RadarOptions` for plot size and motion. |
| `HeatmapChart` | `--ak-heat-value-color`, `--ak-heat-value-size`. Use `HeatmapOptions` for sizes and colors. |
