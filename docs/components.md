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
| `unit`, `precision` | Empty, 2 | Appends a suffix and limits displayed fractional digits. Add a leading space to units such as `" h"`. |
| `format_value` | None | Optional function that formats values and Y ticks, including units. |
| `entry_ms`, `update_ms` | 460, 360 | Configures entry rise and interpolation between frames. A zero duration jumps to the final state. |
| `interactive` | `true` | Enables pointer, touch, and keyboard point inspection. |
| `show_data_table` | `true` | Provides a disclosure with the same data in a table. |
| `empty_message` | `No data in this range` | Displays when every value and annotation is unavailable. |

Update `points` or `options` on the mounted chart to animate between frames. Existing keys move from their visible positions and new values rise from the baseline. The vertical guide and tooltip track the pointer within a slot while the tooltip reads the nearest category. On line charts the dot tracks the guide’s intersection with the rendered line. Touch toggles inspection on tap. Focus the plot and use Left, Right, Home, End, or Escape to inspect or dismiss.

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

`LogOptions` defaults to `compact: true`, `show_time: true`, `show_source: true`, and `show_category: true`. Set `empty_title` and optional `empty_description` for a custom empty state. The component label defaults to “Activity log”.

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

`NavList` is the vertical pill variant. `UnderlineNav` is horizontal and accommodates wrapped items. Both accept `items`, `current`, a landmark `label`, and optional `motion`. A `NavItem` contains `key`, `label`, and `href`. Use `with_icon(fn() -> AnyView)` for decorative icons. Set `current` to the route's matching key to mark the anchor as the current page.

`NavMotion` defaults to hover following, 125 ms entry, and 180 ms movement. Set `follow_hover: false` for focus and selection tracking only. Native anchors handle modified clicks, deep links, and full-page navigation. Keep the landmark mounted across in-page route changes for a continuous transition. Full-page navigation starts a new indicator on the destination page.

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

## Primitives

| API | Props and behavior |
| --- | --- |
| `Button` | Accepts text or view children, an `icon=|| view! { … }` prop, or both. `variant` defaults to `Primary` and also supports `Secondary`, `Outline`, `Ghost`, and `Danger`. `size` defaults to `Medium` with `Small` and `Large` available. `kind` defaults to `Button` with `Submit` and `Reset` available. `disabled` and optional `pressed` accept reactive booleans. Use `on_press=Callback::new(…)` for client actions and `accessible_label` for icon-only buttons. |
| `Checkbox` | Requires a `label`. Supports reactive `checked`, `disabled`, and `indeterminate` states, optional `name` and `value` for forms, `required`, and `on_change=Callback::new(…)`. Use `icon=|| view! { … }` to replace the tick. |
| `Link` | Requires children and `href`. Uses the accent color with a small underline on hover and focus. |
| `Section` | Requires children. Can add `title` and `description`, or let the app supply a custom heading. `flush` removes the card treatment. |
| `Divider` | A native horizontal rule using the border token. |
| `Field` | Wraps a single native input with its `label`. For a `hint`, pass `hint_id` and reference it via the control's `aria-describedby`. |
| `Badge`, `Notice` | Require children and accept `tone`: Neutral, Info, Success, Warning, or Danger. Pass `announce=true` on a notice for a polite status announcement. |
| `EmptyState` | Requires a `title`. Accepts a `description` and optional children for an action or link. |

Use `.ak-input` with text inputs, selects, and text areas. Use native button states for hover, focus, active, and disabled. The theme's `--ak-on-accent` token controls foreground contrast on filled buttons. See [layout and table classes](themes.md#layout-and-form-classes).

A checkbox without a change handler supports regular native forms. For app-managed state, pair `checked` with `on_change`. The callback receives the new boolean. A mixed state uses `indeterminate` and appears after client rendering. Give icon-only buttons an `accessible_label`. Icons in buttons and checkboxes are decorative.
