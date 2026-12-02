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

`NavList` is the vertical pill variant. `UnderlineNav` is horizontal and accommodates wrapped items. Both accept `items`, `current`, a landmark `label`, and optional `motion`. A `NavItem` contains `key`, `label`, and `href`. Use `with_icon(fn() -> AnyView)` for decorative icons. Set `current` to the route's matching key to mark the anchor as the current page. `NavList` accepts `persistent_highlight`, which defaults to true and accepts a boolean or signal. Set it to false to hide the fixed background while the moving pill is elsewhere. The active label retains its accent and current-page semantics.

`NavActionList` uses the same vertical pill for button actions such as choosing a track. Pass a group `label` and render `NavActionItem` children with a `label`, a reactive `current` flag, an `on_press` callback, and an optional `icon` slot. The pill follows the current action while hovered and keyboard-focused rows receive their own highlight. Use stable keys when rendering a reorderable list.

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
| `Section` | Requires children. Can add `title` and `description`, or let the app supply a custom heading. `flush` removes the card treatment. |
| `Divider` | A native horizontal rule using the border token. |
| `Field` | Wraps a single native input with its `label`. For a `hint`, pass `hint_id` and reference it via the control's `aria-describedby`. |
| `Badge`, `Notice` | Require children and accept `tone`: Neutral, Info, Success, Warning, or Danger. Pass `announce=true` on a notice for a polite status announcement. |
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
