# Component reference

Use `use aikyatchi::*;` and `use leptos::prelude::*;` in the examples below. Components take an optional `class` on their root. Props with reactive types accept either a static value or a compatible Leptos signal.

## Charts

Use `LineChart` for trends and `ColumnChart` for categories or signed deltas. Both require a `label` and a `points` vector or signal. Both accept a visible `description` and an `options` value or signal.

```rust
let points = RwSignal::new(vec![
    ChartPoint::new("2026-11-18", "Nov 18", 2.4),
    ChartPoint::new("2026-11-19", "Nov 19", None),
    ChartPoint::new("2026-11-20", "Nov 20", 3.2),
]);

view! {
    <LineChart label="Daily immersion" points=points
        options=ChartOptions { unit: " h".into(), ..Default::default() } />
}
```

The series uses equal-width category slots in the order supplied. Give each point a stable, unique `key`. Duplicate keys keep their first occurrence. Supply `None` for a missing value. Nonfinite values are also treated as gaps. Set `axis_label` to display an abbreviated tick and keep the full label for inspection. Set `detail` for supplemental tooltip and table text. Set `annotation` to a `ChartAnnotation { label, value }` to draw a distinct checkpoint at the same category with its own numeric value.

| `ChartOptions` | Default | Effect |
| --- | --- | --- |
| `x_axis`, `y_axis` | 7 and 5 ticks, no titles | Each `ChartAxis` accepts `title: Option<String>` and `ticks`. Zero hides ticks. Up to 12 ticks are rendered per axis. |
| `minimum`, `maximum` | Automatic | Fixed finite Y bounds clamp visual positions. The tooltip and table retain the original values. |
| `include_zero` | `true` | Includes zero in automatic line bounds. Columns include zero in their automatic bounds. |
| `show_grid` | `true` | Draws horizontal gridlines at Y ticks. |
| `show_zero_line` | `false` | Adds a distinct zero line when zero is within the Y domain. |
| `show_hover_dot` | `true` | Marks the intersection of the pointer guide and the rendered line. The dot follows the curve during animation and hides over gaps. |
| `show_points`, `show_fill` | `false`, `true` | Toggles line dots and area fill. Each isolated value always has a dot. |
| `curve` | `Smooth` | Also supports `Straight` and `Step` lines. |
| `color`, `annotation_color` | Accent, warning | Accepts CSS colors and custom properties. |
| `negative_color`, `column_opacity` | Series color, 0.75 | Give negative columns their own color and set the opacity of all columns. |
| `height`, `line_width` | 256 px, 2 px | Controls plot height and line stroke. |
| `column_width`, `column_radius` | 0.68, 3 SVG units | Controls width as a fraction of a slot and corner roundness. |
| `column_entry` | `ColumnEntry::Grow` | Columns can rise together with `Grow`, rise and fade left to right with `Staggered`, or appear immediately with `None`. Updates still use `update_ms`. |
| `show_column_values` | `true` | Shows formatted values inside columns with enough space. |
| `show_column_highlight` | `true` | Slides a highlight between category slots during inspection. |
| `unit`, `precision` | Empty, 2 | Appends a suffix and limits displayed fractional digits. Add a leading space to units such as `" h"`. |
| `format_value` | None | Optional function that formats values and Y ticks, including units. |
| `entry_ms`, `update_ms` | 460, 360 | Configures entry rise and interpolation between frames. A zero duration jumps to the final state. |
| `interactive` | `true` | Enables pointer, touch, and keyboard point inspection. |
| `show_data_table` | `true` | Provides a disclosure with the same data in a table. |
| `empty_message` | `No data in this range` | Displays when every value and annotation is unavailable. |

Column entry motion starts when the plot first comes into view. All categories fit the available width. Narrow columns omit inline labels and retain values in the tooltip and table. During entry, values appear once they fit inside the bar. Short nonzero bars place their value beside the tip when entry finishes. Zeroes remain available in the tooltip and data table. The tinted band fades in at the first inspected category, slides as pointer or keyboard inspection moves between categories, and fades out when inspection ends. The tooltip follows the pointer on both axes. The inspected bar brightens over 220 ms and eases back to its series color on exit. Set `--ak-chart-value-font` to customize the numeric typeface.

Update `points` or `options` on the mounted chart to animate between frames. Updates within a range interpolate from the visible series. Columns slide and resize around shared dates, with new bars rising and departing bars shrinking to the baseline. Line charts morph between date ranges, keeping shared dates aligned and moving intermediate points in order. On line charts the vertical guide tracks the pointer and the dot follows its intersection with the rendered line. On column charts the highlight follows the selected category and the tooltip tracks the pointer. Full values remain in the tooltip and data table when columns are small. Reduced-motion preferences skip the entry, update and highlight travel. Customize the highlight with `--ak-chart-highlight`, `--ak-chart-highlight-radius` and `--ak-chart-highlight-duration`, and the labels with `--ak-chart-column-value-color`. Touch toggles inspection on tap. Focus the plot and use Left, Right, Home, End, or Escape to inspect or dismiss.

### Multiple lines and legends

Pass additional lines to `LineChart` with `series`, a vector or signal of `LineSeries`. Name the primary `points` line with `series_label`. All series contribute to the same Y scale. The primary points establish the category order, with keys found only in additional series appended in first-seen order. Pass a primary point with `None` to reserve a slot anywhere in the order. Keys absent from an individual line become gaps. Keep both the line and point keys stable for range and data animations.

```rust
let total = vec![
    ChartPoint::new("mon", "Monday", 3.0),
    ChartPoint::new("tue", "Tuesday", 4.5),
];
let mut reading = LineSeries::new(
    "reading", "Reading",
    vec![ChartPoint::new("mon", "Monday", 1.5), ChartPoint::new("tue", "Tuesday", 2.0)],
    "var(--ak-secondary)",
);
reading.symbol = LegendSymbol::Square;

view! {
    <LineChart label="Daily activity" points=total series_label="Total"
        series=vec![reading] legend=LegendPlacement::Bottom />
}
```

Each extra line has its own CSS `color`, optional `line_width`, and `show_fill` (on by default). Set `fill_opacity` or `fill_gradient` for a per-line override. The gradient is a CSS mask, so `none` gives a solid fill. The primary line uses the chart-wide fill tokens. Grid, curve, formatting, and point display come from the shared `ChartOptions`. At each category the tooltip and data table list the series together, including per-point details and annotations.

A multi-line chart shows its legend below the plot by default. Pass `legend` explicitly to show it on a single-series line or column chart. `LegendPlacement` accepts `Top`, `Left`, `Right`, `Bottom`, `Hidden`, or `Custom(String)`, which adds a class to the grid around the plot and legend. Style the named grid areas `plot` and `legend` through that class. To place a legend elsewhere in the document, use `Hidden` and render `ChartLegend` with your own `LegendItem` list.

The marker defaults to `LegendSymbol::Circle`. Set `series_symbol` on the primary line or `legend_symbol` on a column chart. Each extra line and pie slice has its own `symbol`. Other choices are `Square`, `Line`, `Icon(String)` for a glyph, and `Image(String)` for a decorative logo URL.

### Pie and donut charts

```rust
let mut reading = PieSlice::new("reading", "Reading", 14.0);
reading.color = Some("var(--ak-secondary)".into());
reading.detail = Some("Books and articles".into());

view! {
    <PieChart label="Study time by activity"
        slices=vec![reading, PieSlice::new("listening", "Listening", 26.5)]
        options=PieOptions { hole: 0.62, unit: " h".into(), ..Default::default() } />
}
```

Pass a `slices` vector or signal of `PieSlice`. Use positive finite values and stable unique keys. A slice without a color uses the theme palette in input order. Its optional detail appears in the tooltip and table. A keyboard user can tab through individual slices. Pointer hover, touch, and keyboard focus reveal exact values and percentages, with a wider selected slice.

| `PieOptions` | Default | Effect |
| --- | --- | --- |
| `size` | `17rem` | CSS plot width, capped by the available space. |
| `hole` | `0.0` | Inner radius ratio from 0 (pie) to 0.9. |
| `start_angle`, `gap_degrees` | 0°, 6° | Clockwise rotation from the top and the gap at the outer radius. Slice dividers use a constant width through the ring. Narrow slices or small holes can limit the effective gap. |
| `rounding`, `hover_growth` | 2.8, 4 SVG units | Rounded contour and additional selection width. Set either to zero to remove its effect. |
| `entry_ms`, `hover_ms` | 700, 180 | Clockwise sweep and scale-in on mount, and width transition on inspection. Set either to zero for an immediate state change. Reduced-motion preferences apply. |
| `interactive`, `show_data_table` | `true`, `true` | Enables inspection and data disclosure respectively. |
| `legend` | `Bottom` | Uses the same placement options as line charts. |
| `unit`, `precision`, `format_value` | Empty, 1, none | Formats values in the table and tooltip. A formatter overrides the unit and precision. |
| `empty_message` | `No data` | Appears when no slice can be drawn. |

### Range overview

Pass `range=ChartRangeOptions { ..Default::default() }` to opt in on `LineChart` or `ColumnChart`. The overview shows the complete primary series and keeps the existing plot mounted while the selection changes. Drag either handle to resize the visible range. After narrowing the range, drag its interior to move it or press outside it to recenter it. The two labeled sliders also work with Tab, arrow keys, Home, and End.

| Option | Default | Effect |
| --- | --- | --- |
| `label`, `start_label`, `end_label` | Visible range, Range start, Range end | Fieldset and accessible handle names. |
| `initial` | Entire range | Optional inclusive pair of zero-based category indices. |
| `minimum_points` | 2 | Minimum number of visible categories. Clamped to the available count. |

Ranges follow the chart's shared category order and include every series. The table and axes follow the selected window. The brush needs Leptos hydration or CSR to change the plotted range. Server-rendered pages still display the initial chart and data, and the disabled brush shows its initial selection.

### Radar charts

```rust
let axes = [
    RadarAxis::new("reading", "Reading", 100.0),
    RadarAxis::new("listening", "Listening", 100.0),
    RadarAxis::new("recall", "Recall", 100.0),
].to_vec();
let series = vec![RadarSeries::new(
    "This month",
    [("reading", 82.0), ("listening", 94.0), ("recall", 69.0)],
    "var(--ak-accent)",
)];

view! { <RadarChart label="Practice balance" axes=axes series=series /> }
```

Supply at least three unique axes in angular order. Each axis has an independent finite `minimum` and `maximum`. The plot clips out-of-domain readings to the axis while the tooltip and table show their actual values. Missing or nonfinite readings leave gaps. Configure a series using `color`, `symbol`, and optional `fill_opacity`.

`RadarOptions` controls size, start angle, ring count, spokes, labels, plotted points, fill opacity, legend placement, inspection, data disclosure, and number formatting. The default series expands from the center in 580 ms. Set `entry_ms: 0` for immediate display.

### Heatmap charts

```rust
view! {
    <HeatmapChart label="Study minutes"
        columns=vec![HeatmapCategory::new("week-1", "Week 1"), HeatmapCategory::new("week-2", "Week 2")]
        rows=vec![HeatmapCategory::new("mon", "Monday"), HeatmapCategory::new("tue", "Tuesday")]
        cells=vec![HeatmapCell::new("week-1", "mon", 0.0), HeatmapCell::new("week-2", "mon", 32.0)]
        options=HeatmapOptions { unit: " min".into(), ..Default::default() } />
}
```

Column and row vectors set display order. Cells use those keys, so the same component can show weeks by weekday or any pair of categories. Supply zero for a measured zero and omit a pair for missing data. The first finite reading wins if a pair appears more than once. Use `HeatmapCell.detail` for additional inspection text. Tab to the grid and use arrow keys to move between cells. Wide grids scroll horizontally.

`HeatmapOptions` supports explicit bounds, custom intensity colors in low-to-high order, a missing color, cell size, gap, corner radius, row and column labels, optional text values, number formatting, legend placement, and an accessible data table. The entry progresses from the first column to the last in 620 ms. Set `entry_ms: 0` for immediate display. All chart entry and range animations respect reduced motion.

## Log views

```rust
let mut synced = LogEntry::new("session-42", "Session synced");
synced.detail = Some("42 minutes of listening".into());
synced.time = Some("18:42".into());
synced.datetime = Some("2026-11-20T18:42:00Z".into());
synced.source = Some("Miiru".into());
synced.category = Some("Immersion".into());
synced.tone = Tone::Success;
view! { <LogView entries=vec![synced] label="Recent activity" /> }
```

`LogView` preserves the order supplied. Filter or sort in the app and update `entries`. Every row needs a unique `key` and `title`. Optional `href` links the title. `time` is display text and `datetime` is the machine-readable counterpart. `detail`, `source`, and `category` are optional. Use category or title text to communicate warning and error states alongside `tone`.

`LogOptions` defaults to `compact: true`, `show_time: true`, `show_source: true`, and `show_category: true`. Set `empty_title` and optional `empty_description` for a custom empty state. The component label defaults to “Activity log”. With the browser module loaded, changes in content height animate by default over 220 ms, including transitions to and from the empty state. Set `animate: false` or `animation_ms: 0` for immediate layout. Reduced motion also uses immediate layout.

## Counters

```rust
let metric = RwSignal::new(1234.5);
view! {
    <Counter value=metric options=CounterOptions {
        decimals: 1,
        grouping: Some(','),
        suffix: " h".into(),
        ..Default::default()
    } />
}
```

The initial animation counts from zero. Subsequent changes roll only the changed numeric glyphs. Prefixes, suffixes, and punctuation remain separate from the rolling motion. The accessible text always reports the final value, including during entry. Use `announce: true` for meaningful dynamic metrics that should be read aloud.

`CounterOptions` defaults to zero decimal places, a minimum of one integer digit, no grouping, decimal separator `'.'`, empty prefix and suffix, a 650 ms entry, and a 180 ms digit transition. Set `minimum_integer_digits` for zero padding. Use `grouping` and `decimal_separator` to choose separators explicitly. Use zero durations for immediate rendering. Nonfinite values render as an em dash. Extremely large finite values (at least 10²¹ in magnitude) render directly on entry.

## Navigation

```rust
let current = RwSignal::new("activity".to_owned());
view! {
    <UnderlineNav label="Learner data" current=current items=vec![
        NavItem::new("overview", "Overview", "/learning"),
        NavItem::new("activity", "Activity", "/learning/activity"),
    ] />
}
```

`NavList` is the vertical pill variant. `UnderlineNav` is horizontal and accommodates wrapped items. Both accept `items`, `current`, a landmark `label`, and optional `motion`. A `NavItem` contains `key`, `label`, and `href`. Use `with_icon(fn() -> AnyView)` for decorative icons. Set `icons_only=true` on `NavList` for a compact rail. Links with icons keep an accessible name and a hover title. Set `current` to the route's matching key to mark the anchor as the current page. `NavList` accepts `persistent_highlight`, which defaults to true and accepts a boolean or signal. Set it to false to hide the fixed background while the moving pill is elsewhere. The active label retains its accent and current-page semantics.

`NavActionList` uses the same vertical pill for button actions such as choosing a track. Pass a group `label` and render `NavActionItem` children with a `label`, a reactive `current` flag, an `on_press` callback, and an optional `icon` slot. The pill follows the current action while hovered and keyboard-focused rows receive their own highlight. Use stable keys when rendering a reorderable list.

`NavMotion` defaults to hover following, 125 ms entry, and 180 ms movement. Set `follow_hover: false` for focus and selection tracking only. Native anchors handle modified clicks, deep links, and full-page navigation. Keep the landmark mounted across in-page route changes for a continuous transition. Full-page navigation starts a new indicator on the destination page.

### Navigation trees

Use `NavTree` for nested routes. Each item is a regular `NavItem` wrapped in a `NavTreeItem`. Pass the active route as `current` and keep keys unique across the tree.

```rust
let charts = NavTreeItem::from(NavItem::new("charts", "Charts", "/charts"))
    .with_children(vec![
        NavItem::new("line", "Line charts", "/charts/line").into(),
        NavItem::new("radar", "Radar charts", "/charts/radar").into(),
    ]);

view! { <NavTree items=vec![charts] current="radar" label="Examples" /> }
```

By default a branch opens when its parent or a descendant is current. Use `.with_visibility(NavBranchVisibility::Always)` on any parent to keep that branch visible. Children default to their own active-path policy. `NavMotion` configures the moving highlight, hover following, and transition duration. The branch rail and indent have theme tokens. All open links keep their native keyboard and browser navigation.

### Documentation outline

`DocumentationOutline` displays the page name and nested heading links. Provide `DocHeading::new(level, id, label)` entries in document order, or generate the outline and stable IDs from the same Markdown source.

```rust
let source = "## Getting started\n\n### Installation\n\n## Configuration";

view! {
    <DocumentationOutline page="Setup" page_href="/setup"
        headings=markdown_outline(source, "setup-") />
    <Markdown source=source heading_prefix="setup-" />
}
```

Use a distinct `heading_prefix` per Markdown block if a page renders several documents. The outline starts with all native heading links available from the server. Enhancement highlights the current fragment or reading position and opens its ancestors. A heading with children also has a toggle so readers can explore its links before jumping. Set `OutlineOptions::expand_all` to keep the complete hierarchy visible, `follow_scroll: false` to track anchor selection only, or adjust `scroll_offset` and `transition_ms` for your layout.

## Tables

Use `Table` for reports, comparison views, and activity with consistent columns. Provide a `label` for the caption and scroll region, header rows in `head`, body rows as children, and optional footer rows in `foot`. Set `visible_caption=true` to display the caption. Use native `th` cells with `scope="col"` or `scope="row"`, and `td` cells for values. Cells can contain text, links, badges, controls, or other views.

```rust
view! {
    <Table label="Weekly activity"
        options=TableOptions { header: TableHeader::Accent, striped: true, ..Default::default() }
        head=|| view! {
            <tr><th scope="col">"Date"</th><th scope="col" data-align="end">"Duration"</th></tr>
        }>
        <tr><th scope="row">"Friday"</th><td data-align="end">"76 min"</td></tr>
    </Table>
}
```

| `TableOptions` | Default | Effect |
| --- | --- | --- |
| `header` | `Tinted` | Choose a subtle fill, `Plain` for the surface color, or `Accent` for the theme accent. |
| `density` | `Comfortable` | `Compact` and `Spacious` change cell padding. |
| `borders` | `Rows` | `None` removes cell borders. `Grid` adds column separators. |
| `striped`, `hover_rows` | `false`, `true` | Controls alternating backgrounds and the hover highlight. |
| `sticky_header`, `sticky_row_headers` | `false`, `false` | Pins the heading and the leading header cell during scrolling. |
| `framed` | `true` | Adds an outer border and rounded corners. |
| `min_width`, `max_height` | Automatic | Optional CSS lengths. Use a minimum width for column readability and a maximum height for vertical scrolling. |

Pass a signal to `options` to switch styles at runtime. Set `data-align="end"` for numbers, `data-align="center"` for centered cells, and `data-nowrap` for values that should stay on one line. The scroll region is keyboard-focusable. The app can supply reactive rows, sort controls, or an empty-state cell spanning the columns.

## Markdown

```rust
view! {
    <Markdown source=include_str!("../docs/guide.md")
        options=MarkdownOptions {
            table: TableOptions { striped: true, ..Default::default() },
            ..Default::default()
        } />
}
```

`Markdown` renders CommonMark headings, lists, links, images, blockquotes, and code, plus GitHub tables, task lists, strikethrough, and alerts. Both `source` and `options` take static values or Leptos signals. Tables use the same responsive layout and options as `Table`.

| `MarkdownOptions` | Default | Effect |
| --- | --- | --- |
| `table` | `TableOptions::default()` | Sets styling and scrolling for every table in the document. |
| `table_label`, `visible_table_captions` | “Table”, false | Sets the caption prefix plus a number in document order. The caption is accessible by default and can also be visible. |
| `table_row_headers` | false | Gives the first body column row-header semantics. Enable it with `table.sticky_row_headers` to pin that column. |
| `alerts` | true | Enables Note, Tip, Important, Warning, and Caution alerts. |
| `show_alert_icons` | true | Shows a decorative icon next to each alert title. The title stays visible when icons are hidden. |
| `images` | true | Renders images with supported URLs. Disable to render their alt text. |

Use the GitHub form `> [!NOTE]` on the first line of a quote. The renderer also accepts `> [NOTE]` without the exclamation point. `[ERROR]` and `[!ERROR]` are aliases for the red Caution variant. A quote without a marker gets a neutral rounded rail. See [theme overrides](themes.md#picker-slider-and-markdown-tokens) for quote and alert customization.

Embedded HTML appears as escaped text. Links accept relative destinations, HTTP, HTTPS, and email links. Images accept relative destinations, HTTP, and HTTPS. Task list marks are display-only.

## Primitives

| API | Props and behavior |
| --- | --- |
| `Button` | Accepts text or view children, an `icon=|| view! { … }` prop, or both. `variant` defaults to `Primary` and also supports `Secondary`, `Outline`, `Ghost`, and `Danger`. `size` defaults to `Medium` with `Small` and `Large` available. `kind` defaults to `Button` with `Submit` and `Reset` available. `disabled` and optional `pressed` accept reactive booleans. Use `on_press=Callback::new(…)` for client actions and `accessible_label` for icon-only buttons. |
| `SegmentedPicker` | Native single-choice radio group with a moving pill. See the example below. |
| `ProgressBar` | Animated determinate completion with optional visible label and percentage. |
| `LoadingSpinner` | Indeterminate loading ring with a customizable arc and move-and-pause timeline. |
| `Slider` | Labeled native range input with a themed track and thumb. Pass a static or reactive `value`. |
| `Checkbox` | Requires a `label`. Supports reactive `checked`, `disabled`, and `indeterminate` states, optional `name` and `value` for forms, `required`, and `on_change=Callback::new(…)`. Use `icon=|| view! { … }` to replace the tick. |
| `Link` | Requires children and `href`. Uses the accent color with a small underline on hover and focus. |
| `Section` | A borderless surface with optional `title` and `description`. Use `flush` for a transparent section without padding. |
| `Divider` | A native horizontal rule using the border token. |
| `Field` | Wraps a single native input with its `label`. For a `hint`, pass `hint_id` and reference it via the control's `aria-describedby`. |
| `Badge`, `Notice` | Require children and accept `tone`: Neutral, Info, Success, Warning, or Danger. Badges use a borderless pill with bold text in the same tone as the fill. Pass `announce=true` on a notice for a polite status announcement. |
| `EmptyState` | Requires a `title`. Accepts a `description` and optional children for an action or link. |

Use `.ak-input` with text inputs, selects, and text areas. Use native button states for hover, focus, active, and disabled. The theme's `--ak-on-accent` token controls foreground contrast on filled buttons. See [layout and table classes](themes.md#layout-and-form-classes).

A checkbox without a change handler supports regular native forms. For app-managed state, pair `checked` with `on_change`. The callback receives the new boolean. A mixed state uses `indeterminate` and appears after client rendering. Give icon-only buttons an `accessible_label`. Icons in buttons and checkboxes are decorative.

### Segmented picker

```rust
let range = RwSignal::new("14".to_owned());
view! {
    <SegmentedPicker name="chart-range" label="Chart range" selected=range
        size=ButtonSize::Small
        items=vec![
            PickerItem::new("7", "7 days"),
            PickerItem::new("14", "14 days"),
            PickerItem::new("30", "30 days")
                .with_color("var(--ak-secondary)")
                .with_selected_color("var(--ak-success)"),
        ]
        on_change=Callback::new(move |value| range.set(value)) />
}
```

Use two to five exclusive choices and give each choice a unique string value. Each picker in the same form needs a distinct `name`. `PickerItem` supports a CSS `color` for the follower and an optional decorative `icon`. Use `selected_color` to set an independent selected-label color, and individual choices can be `disabled`. Use the picker’s `disabled` or `required` props for the entire group. Default size is `Medium`. Use `stretch` to fill the container or `show_label` to show the group legend.

The picker shares `NavMotion` with the navigation components. With the browser module loaded, one highlight follows hover and keyboard focus. The selected label keeps its accent while the pill is over another option. You can click an option or drag from an enabled option and release over another. Releases outside the picker or over disabled choices leave the selection intact. Set `drag_select=false` to disable dragging. Set a selected signal and change callback for application state. In a server-rendered form, render the initial selection and submit the radio value normally. Arrow keys move through enabled options using native radio behavior.

### Slider

```rust
let volume = RwSignal::new(65.0);
view! {
    <Slider name="volume" label="Playback volume" value=volume
        options=SliderOptions { step: Some(5.0), ..Default::default() }
        on_input=Callback::new(move |value| volume.set(value)) />
}
```

`SliderOptions` defaults to a 0–100 range in steps of 1. Set `step: None` for continuous input. The `label` is visible and the optional `name` submits the value in a native form. Use `on_input` for live updates or `on_change` for committed values. `disabled` and `value` accept signals. Style the track and thumb with [CSS tokens](themes.md#picker-slider-and-markdown-tokens).

### Progress bar

```rust
let done = RwSignal::new(24.0);
view! {
    <ProgressBar label="Sessions imported" value=done
        options=ProgressOptions {
            max: 40.0,
            show_label: true,
            show_percentage: true,
            ..Default::default()
        } />
}
```

The bar uses a native named progress element for assistive technology. The visual fill moves from its current width to the new value when a signal updates. Values are clamped to 0–`max`. An invalid maximum falls back to 100.

`ProgressOptions` defaults to `max: 100.0`, `animate: true`, and a 300 ms transition. The label and percentage are visually hidden unless enabled. Pass `animate: false` or `transition_ms: 0` for immediate updates. The reduced-motion preference also makes updates immediate. Use [CSS tokens](themes.md#progress-and-loading-tokens) for the track, fill, height, corners, and easing.

### Loading spinner

```rust
view! {
    <LoadingSpinner label="Syncing sessions"
        options=SpinnerOptions {
            show_label: true,
            timeline: vec![
                SpinnerStep::new(0.25, 220, 200),
                SpinnerStep::new(0.5, 220, 200),
                SpinnerStep::new(0.75, 220, 200),
                SpinnerStep::new(1.0, 220, 200),
            ],
            ..Default::default()
        } />
}
```

Use the spinner for work with an unknown completion percentage. A named, indeterminate progress element provides its accessible state. The browser module animates the visible SVG arc. Both the static arc and the accessible state are available in server-rendered HTML.

| `SpinnerOptions` | Default | Effect |
| --- | --- | --- |
| `arc_fraction` | 0.16 | Fraction of the circle painted with the accent. |
| `stroke_width`, `rounded` | 3.0, true | Stroke width in SVG viewBox units and whether the arc has rounded ends. |
| `clockwise`, `start_degrees` | true, −90 | Direction and starting angle. |
| `show_label` | false | Shows the accessible label beside the ring. |
| `timeline` | Four quarter turns, 240 ms travel and 200 ms pause each | Ordered move-and-pause steps for one revolution. An empty timeline stays static. |

A `SpinnerStep` targets an absolute fraction of a revolution from 0 to 1. The second and third arguments to `SpinnerStep::new` are travel and pause times in milliseconds. Set `easing` on individual steps. Targets are clamped to forward progress within the revolution. A partial timeline completes the remaining turn smoothly before it repeats. To spin continuously, use one step to 1.0 with zero pause and `SpinnerEasing::Linear`.

The `paused` prop takes a boolean or signal and holds the current arc position. Provide a pause control if a spinner may run alongside other interactive content for a sustained period. The arc stays visible and static under reduced motion. Use [CSS tokens](themes.md#progress-and-loading-tokens) for size and colors.


## Search input

`SearchInput` renders a native GET form. Pass a unique `id`, accessible `label`, and the host page's `action`. Set `value` from the current query. A hydrated or CSR app can handle submission with `on_search=Callback::new(|query: String| ...)`. Optional `fields` add hidden filters or other form fields, and `icon` replaces the submit icon. Use `ToChildren::to_children(|| view! { … })` for either slot.

```rust
view! {
    <SearchInput id="library-search" label="Search the library" action="/search"
        options=SearchOptions {
            placeholder: "Songs, albums and artists".into(),
            storage_key: "my-app.library-search".into(),
            ..Default::default()
        } />
}
```

| `SearchOptions` | Default | Effect |
| --- | --- | --- |
| `name`, `placeholder`, `submit_label` | `q`, `Search`, `Search` | Submitted query parameter, input prompt, and button name. |
| `storage_key` | Empty | Keeps recent searches in memory until the component unmounts. Set an app-specific local storage key for persistence. |
| `max_recents`, `max_length` | 7, 120 | Limits recent searches and input length. Use zero recents to disable history. |
| `recents_label`, `remove_label` | `Recent searches`, `Remove search for` | Panel heading and accessible prefix for per-query removal. |
| `max_width`, `backdrop_filter` | `32rem`, none | CSS maximum width and optional idle backdrop effect. |

Recent searches appear on focus or click. Typing a nonempty query, leaving the form, or pressing Escape closes the panel. Tab moves through recent entries and their remove buttons. Selecting a recent entry submits it through the same form. The panel folds away and fades while the input and its recents still appear joined.

## Carousel

`Carousel` is a native scroll-snap list with optional previous and next controls. Each direct child becomes a list item. For data-driven markup, produce a `Fragment` whose `nodes` are the individual item views. Pass a meaningful `label` and let the host render card content, links, and loading states.

```rust
view! {
    <Carousel label="Singles and EPs" options=CarouselOptions {
        max_visible: 4,
        max_items: Some(12),
        arrows: CarouselArrows::Sides,
        ..Default::default()
    }>
        <a href="/releases/sunroom">"Sunroom"</a>
        <a href="/releases/window-rain">"Window Rain"</a>
    </Carousel>
}
```

| `CarouselOptions` | Default | Effect |
| --- | --- | --- |
| `max_width`, `min_item_width`, `gap` | `100%`, `9rem`, `1rem` | CSS lengths for the shelf, cards, and spacing. |
| `max_visible`, `max_items` | 6, all | Maximum full-size cards across and optional limit on rendered items. |
| `arrows` | `TopRight` | Also supports `TopLeft`, `BottomLeft`, `BottomRight`, `Sides`, and `Hidden`. Controls hide when all items fit. |
| `step` | One visible page | Supply a number of items per arrow click for a fixed step. |
| `previous_label`, `next_label` | `Previous items`, `Next items` | Accessible button names. Use `previous_icon` and `next_icon` to replace the visuals. |
| `show_scrollbar` | `false` | Set to `true` to show the native scrollbar. It remains available before browser enhancement. |
| `status_format` | `Item {first} of {total}` | Localizable live announcement after the visible position settles. |

The track can be reached by keyboard and scrolls using native browser behavior. It also supports touch and trackpad scrolling. Arrow buttons stay in focus at the ends so users can reverse direction without chasing focus.

## Tooltip

`Tooltip` wraps one focusable trigger. Pass a unique `id` and static or reactive `text`. The defaults show a borderless text surface on hover or keyboard focus and let the pointer move onto it before dismissing. Escape dismisses an open tooltip without moving focus off its trigger.

```rust
view! {
    <Tooltip id="local-only" text="Stored on this device">
        <Button variant=ButtonVariant::Outline>"Local storage"</Button>
    </Tooltip>
}
```

| `TooltipOptions` | Default | Effect |
| --- | --- | --- |
| `placement` | `Top` | Also supports `Right`, `Bottom`, and `Left`. Flips and clamps at viewport edges. |
| `dismiss` | `Leave` | Choose `After(milliseconds)` for a timer or `CloseButton` to stay open until explicitly dismissed. |
| `keep_open_on_hover` | `true` | Keep a leave-dismissed tip open when the pointer moves onto its surface. |
| `show_close`, `close_label` | `false`, `Close tooltip` | Optionally supply a close button and its label. The close-button policy includes one automatically. |
| `open_on_click` | `false` | Also open when the trigger is activated by click, tap, or keyboard. |

Use `content=ToChildren::to_children(|| view! { … })` to add formatted text, links, and buttons. Use `open_on_click` and the close-button policy for interactive content that users can reach by tabbing from the trigger. Keep required information visible inline or behind an explicit help button. Use `class` for the trigger wrapper and `surface_class` for the panel. Charts and player controls reuse the same tooltip surface, with placement and timing tailored to inspection or playback.

## Media player

Aikyatchi provides a composable, domain-agnostic media player suite styled with the active theme's surface, border, and accent tokens.

### Container and overlay slots

`MediaPlayer` wraps your media element (`children`) with optional slots for `subtitles`, `controls`, `feedback`, `notification`, and `action_pill`. Set `controls_visible` to a reactive boolean signal to control the dock. Set `auto_hide_ms` to hide the dock during video playback after a period of inactivity. The subtitle and action pill slots shift with the dock.

```rust
view! {
    <MediaPlayer controls_visible=controls_visible auto_hide_ms=5000
        subtitles=move || view! { <span>"Current subtitle line"</span> }
        feedback=move || view! { <PlayerFeedback state=feedback_state /> }
        notification=move || view! { <PlayerNotification state=notification_state /> }
        action_pill=move || view! {
            <PlayerActionPill label="Skip intro" shortcut="S" visible=show_skip
                on_press=Callback::new(move |_| skip_intro()) />
        }
        controls=move || view! {
            <PlayerTimeline current_time=time duration=duration
                segments=segments buffered=buffered buffering=buffering
                preview=preview on_seek=on_seek on_hover=on_hover />
            <PlayerControlBar left=left_controls right=right_controls />
        }>
        <video src="/media/sample.mp4" />
    </MediaPlayer>
}
```

### Segmented timeline

`PlayerTimeline` accepts `current_time`, `duration`, optional `segments: Signal<Vec<TimelineSegment>>`, `buffered: Signal<Vec<BufferedRange>>`, `buffering: Signal<bool>`, and `preview: Option<Signal<Option<TimelinePreview>>>` (or a custom `preview_thumbnail` view slot).

- Chapters are rendered as separated segments with proportional widths; any uncovered span is filled automatically. Set `TimelineSegment::with_marked(true)` for subtle secondary theme tinting (e.g. intro or outro sections).
- Buffered ranges are clipped and rendered inside each segment.
- Hovering a segment thickens that specific segment slightly and positions the floating hover preview popover clamped to the track bounds. Set `show_hover_preview=false` to hide the popover while keeping seeking and any `on_hover` callback available.
- Setting `buffering=true` smoothly morphs the playhead thumb into a rotating loading ring directly on the track.

### Control bar, collapsible volume, and settings popover

- `PlayerControlBar` arranges `left` and `right` regions in a single row, composed with `PlayerControlGroup`, `PlayerControlSeparator`, `PlayerControlButton`, `PlayerActionButton` (stateful `Idle` / `Pending` / `Success` / `Error` micro-animations for async capture/sync actions), and `PlayerTimeDisplay` (click to toggle between elapsed and remaining time). When the player narrows, overflowing secondary buttons automatically move into the Settings popover's `"More controls"` section while preserving their live state and the user's customized order.
- `PlayerVolumeControl` pairs a dynamic mute button with a slider tray that expands smoothly on hover or focus, collapses when idle, and supports mouse-wheel volume adjustment in 5% increments (preventing page scroll while hovered).
- `PlayerSettingsPopover` expands upward from the control bar. The playback speed arrows move to the next 0.25× step in the chosen direction. As an example, down from 2.2× lands at 2×. The editable number preserves custom rates, and both inputs clamp to 0.05×–10× by default. Pass `speed_options=PlayerSpeedOptions { min, max, step }` to customize the bounds and increment. The host applies rates through `on_speed_change` and can account for the media engine’s supported range. An empty `speeds` list hides the speed control. The quality list appears with two or more choices and shares the navigation list's animated hover and focus highlight. The selected quality shows a checkmark. Mark the toggle button with `settings_trigger=true` and pass its open signal as `active`.

### Music playback controls

`MusicPlayerControls` combines the shared seek timeline, buffering ring, time display, and volume slider with play/pause, previous/next, shuffle, and repeat controls. Supply signals for `track_title`, `current_time`, `duration` (seconds), `playing`, and `volume` (0–1). The optional `buffered`, `buffering`, `muted`, `shuffle`, and `repeat` signals default to empty or false.

The host owns the audio element and queue. Wire media events to the signals, and supply `on_play_toggle`, `on_previous`, `on_next`, `on_shuffle_toggle`, `on_repeat_toggle`, `on_seek`, `on_volume_change`, and `on_mute_toggle` to handle user input. Keep the controls mounted and reset `current_time` and `buffered` when the track changes so the timeline animates back to the start. A duration of zero disables seeking until metadata is available. See the [music demo](../demo/src/music.rs) for a native audio element and queue.

### Action feedback, notifications, gestures, and Picture-in-Picture

- `PlayerFeedback` fades the play and pause icons over 500 ms and shows seek icons and the seek duration on the matching side. Repeated taps on the media surface add to the displayed duration. Pass `Volume(level, muted)` for hotkey-driven changes to reveal the volume slider for one second. The slider's own callbacks can update volume directly. `Speed` and `Custom` render through `PlayerNotification`. Increment `PlayerFeedbackState.id` on each new event.
- `PlayerNotification` uses the `MediaPlayer` notification slot for player status, including card updates. It slides in from the left over 200 ms, shows a countdown over the one-second default display time, and slides out to the left over 200 ms. Configure the display time with `PlayerNotificationState::with_auto_dismiss_ms`. A zero duration or `Pending` status keeps the notification visible. Reuse an ID to update from pending to success or error, and increment it for a new notification. Hover or keyboard focus pauses the countdown. `PlayerToast` and the `toast` slot remain available for existing callers.
- `PlayerActionPill` renders an animated floating pill button positioned on the bottom-left above the control dock by default (configurable via `MediaPlayer`'s `pill_align: PlayerPillAlign`).
- `PlayerInfoModal` renders a persistent informational modal inside `MediaPlayer`'s `modal` slot that remains open until explicitly dismissed via its close button, backdrop click, or `Escape`.
- `MediaPlayer` uses a transparent control dock by default. Set `frameless_dock=false` for a solid surface. The browser module handles fullscreen and media surface gestures, including directional seek pulses. Picture-in-Picture moves the live player into a Document Picture-in-Picture window, where controls and selectable subtitle text remain part of the page. Where that API is unavailable, the full player floats inside the tab. Use `on_pip_change` to synchronize state when the user closes the window, and `on_key_down` for player shortcuts that should work in either document. For controls supplied through custom slots, attach element listeners such as Leptos `on:click:capture` so they keep working after the move.

### Visual drag-and-drop player bar customizer and extensible controls

- `PlayerCustomControl` (`PlayerControlKind`: `Action`, `Toggle`, `Stateful`) lets host apps register custom controls once with `id`, `label`, `icon`, `shortcut`, `priority`, and `default_zone`, then derive both the default `PlayerBarLayout::from_controls(&controls)` and `PlayerBarCustomizer` items (`to_bar_item`).
- `PlayerBarCustomizer` renders a live mock preview of the control bar alongside four drag-and-drop zones (`LeftBar`, `RightBar`, `SettingsPopover`, `Hidden`). Supply `items: Vec<PlayerBarControlItem>`, `layout: Signal<PlayerBarLayout>`, optional `default_layout` (enabling the reset button), and `on_change: Callback<PlayerBarLayout>`. The browser module handles pointer drag-and-drop with a floating ghost, live drop indicators, and FLIP reorder animations while keeping keyboard move controls available on every chip.

### Collapsible cue / transcript sidebar

Wrap `MediaPlayer` in `PlayerLayout` and supply a `PlayerCueSidebar` in its `sidebar` slot (`sidebar_open` controls the smooth horizontal collapse/expand transition, stacking below on narrow viewports).

- `PlayerCueSidebar` accepts `title`, `open`, `cues: Signal<Vec<PlayerCueItem>>`, optional `active_key: Signal<Option<String>>`, optional `row_actions: Signal<Vec<PlayerCueAction>>`, `on_select`, `on_row_action`, and `on_close`.
- The header shows a live item count badge; rows highlight the active cue, smoothly auto-scroll within the sidebar list when the active cue changes, and reveal compact inline per-row action buttons on hover, focus, or active state.

### Forecast lines and report layouts

Pass ordered numeric point keys (for example epoch days) and set `ChartOptions::numeric_key_spacing` to space observations by elapsed time. Supply a point key in `projected_after` to draw dotted continuations for every series from that observation. Set `projection_label` to add a named vertical guide at that date. Use the same keys across series and give points human-readable labels for tooltips and short month/year axis labels. Missing observations can use `None`. The legend, data table, annotations, keyboard inspection, fills and update motion work as in LineChart.

| Component | Configuration |
| --- | --- |
| Reveal | A reactive `open` signal animates content height. Closed content is inert. Set `--ak-reveal-ms` to tune timing. |
| PanelGrid | Supply panel children and a minimum column width with `min_rem`. |
| GoalProgress | Supply a label, current and target values, a formatted reading, and optional remaining text. |
| PreferenceGroup | Groups related controls under a fieldset legend. |
| MediaShelf | Set preferred and maximum card widths with `card_rem` and `max_rem`. |
| ActionList | Supply a label and list items containing metadata and controls. |
| FilterMenu | Supply the summary label and filter controls. Uses native disclosure. |
| CollectionDialog | Mount when open. Supply an accessible label, children and an `on_close` callback to unmount on Escape or backdrop dismissal. Set `--ak-dialog-width` for the maximum width. |

MotionRegion animates changes to its reactive state key while keeping its child nodes mounted. Existing landmarks can opt into the same effect with a reactive data-ak-motion attribute. Reveal and MotionRegion respect reduced motion.

TrendCard arranges a title and description with optional controls and summary slots above its chart. MilestoneCard accepts reactive estimate, complete and upcoming states plus progress rows as children. ChoiceTile accepts a native radio name and value, selected signal, select callback, text, optional unit and an icon child.

Enable `ChartOptions::show_annotation_labels` to show milestone names alongside the markers. All annotations remain available in the tooltip and chart data.

For a calendar axis, enable `explicit_axis_labels` and set `ChartPoint::axis_label` only on the desired dates. Set `emphasis_marker` on an annotated point for a target symbol, and `annotation_snap_px` to the pointer capture radius in pixels. Pass `data_summary` to LineChart to include a milestone list above the readings in its data disclosure.

For a numeric calendar axis, pass `ChartOptions::bands` with labeled start and end keys and a theme color. Bands clip to the active range as the overview handles move. Point at a band label to inspect the observation nearest the center of its visible window.
