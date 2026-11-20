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
| `show_points`, `show_fill` | `false`, `true` | Toggles line dots and area fill. Each isolated value always has a dot. |
| `curve` | `Smooth` | Also supports `Straight` and `Step` lines. |
| `color`, `annotation_color` | Accent, warning | Accepts CSS colors and custom properties. |
| `height`, `line_width` | 256 px, 2 px | Controls plot height and line stroke. |
| `column_width`, `column_radius` | 0.68, 3 SVG units | Controls width as a fraction of a slot and corner roundness. |
| `unit`, `precision` | Empty, 2 | Appends a suffix and limits displayed fractional digits. Add a leading space to units such as `" h"`. |
| `format_value` | None | Optional function that formats values and Y ticks, including units. |
| `entry_ms`, `update_ms` | 460, 360 | Configures entry rise and interpolation between frames. A zero duration jumps to the final state. |
| `interactive` | `true` | Enables pointer, touch, and keyboard point inspection. |
| `show_data_table` | `true` | Provides a disclosure with the same data in a table. |
| `empty_message` | `No data in this range` | Displays when every value and annotation is unavailable. |

Update `points` or `options` on the mounted chart to animate between frames. Existing keys move from their visible positions and new values rise from the baseline. The vertical guide and tooltip track the pointer within a slot while the tooltip reads the nearest category. Touch toggles inspection on tap. Focus the plot and use Left, Right, Home, End, or Escape to inspect or dismiss.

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

## Primitives

| API | Props and behavior |
| --- | --- |
| `Button` | Requires children. `variant` defaults to `Primary` and also supports `Secondary`, `Outline`, `Ghost`, and `Danger`. `size` defaults to `Medium` with `Small` and `Large` available. `kind` defaults to `Button` with `Submit` and `Reset` available. `disabled` and optional `pressed` accept reactive booleans. Use `on_press=Callback::new(…)` for client actions and `accessible_label` for icon-only buttons. |
| `Link` | Requires children and `href`. Uses the accent color with a small underline on hover and focus. |
| `Section` | Requires children. Can add `title` and `description`, or let the app supply a custom heading. `flush` removes the card treatment. |
| `Divider` | A native horizontal rule using the border token. |
| `Field` | Wraps a single native input with its `label`. For a `hint`, pass `hint_id` and reference it via the control's `aria-describedby`. |
| `Badge`, `Notice` | Require children and accept `tone`: Neutral, Info, Success, Warning, or Danger. Pass `announce=true` on a notice for a polite status announcement. |
| `EmptyState` | Requires a `title`. Accepts a `description` and optional children for an action or link. |

Use `.ak-input` with text inputs, selects, and text areas. Use native button states for hover, focus, active, and disabled. The theme's `--ak-on-accent` token controls foreground contrast on filled buttons. See [layout and table classes](themes.md#layout-and-form-classes).
