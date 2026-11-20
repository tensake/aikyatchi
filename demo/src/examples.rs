use aikyatchi::*;
use leptos::prelude::*;

const IMMERSION: [f64; 30] = [
    1.1, 2.2, 1.8, 3.5, 2.2, 2.7, 4.0, 2.6, 4.1, 3.6, 5.2, 3.1, 4.7, 5.3, 3.8, 5.8, 3.8, 4.8, 4.1,
    6.2, 5.6, 7.4, 5.4, 6.1, 8.3, 6.8, 8.8, 8.0, 10.5, 9.6,
];

fn immersion_point(index: usize) -> ChartPoint {
    let day = index + 1;
    let mut point = ChartPoint::new(format!("nov-{day}"), format!("Nov {day}"), IMMERSION[index]);
    if day == 24 {
        point.annotation = Some(ChartAnnotation {
            label: "Checkpoint".into(),
            value: 6.1,
        });
        point.detail = Some("Weekly review completed".into());
    }
    point
}

#[component]
pub fn Charts() -> impl IntoView {
    let days = RwSignal::new(14_usize);
    let ranges = [7, 14, 30]
        .into_iter()
        .map(|range| PickerItem::new(range.to_string(), format!("{range} days")))
        .collect::<Vec<_>>();
    let visible = Signal::derive(move || (30 - days.get()..30).map(immersion_point).collect());
    let total = Signal::derive(move || IMMERSION[30 - days.get()..].iter().sum::<f64>());
    let shape = RwSignal::new(false);
    let line_options = Signal::derive(move || ChartOptions {
        height: 225,
        maximum: Some(12.0),
        unit: " h".into(),
        curve: if shape.get() {
            LineCurve::Step
        } else {
            LineCurve::Smooth
        },
        ..Default::default()
    });
    let delta = (23..30)
        .map(|index| {
            let mut point = immersion_point(index);
            point.annotation = None;
            point.detail = None;
            point.value = Some(IMMERSION[index] - IMMERSION[index - 1]);
            point
        })
        .collect::<Vec<_>>();
    let column_options = ChartOptions {
        height: 154,
        y_axis: ChartAxis {
            title: None,
            ticks: 3,
        },
        minimum: Some(-3.0),
        maximum: Some(3.0),
        color: "color-mix(in srgb, var(--ak-success) 64%, #071c17)".into(),
        negative_color: Some("color-mix(in srgb, var(--ak-danger) 77%, #92303e)".into()),
        show_zero_line: true,
        column_radius: 1.25,
        column_opacity: 0.94,
        unit: " h".into(),
        ..Default::default()
    };
    view! {
        <div class="demo-example-stack">
            <Section class="demo-chart-card">
                <div class="demo-card-heading">
                    <div>
                        <h2>"Immersion over time"</h2>
                        <p>"Daily listening and reading hours"</p>
                    </div>
                    <SegmentedPicker name="chart-range" label="Chart range" size=ButtonSize::Small
                        items=ranges
                        selected=Signal::derive(move || days.get().to_string())
                        on_change=Callback::new(move |value: String| {
                            if let Ok(range) = value.parse() { days.set(range); }
                        }) />
                </div>
                <div class="demo-chart-summary">
                    <div>
                        <strong><Counter value=total options=CounterOptions {
                            decimals: 1, suffix: " h".into(), ..Default::default()
                        } /></strong>
                        <span>"Total in range"</span>
                    </div>
                    <div class="demo-chart-legend" aria-hidden="true">
                        <span><i class="demo-legend-line"></i>"Immersion"</span>
                        <span><i class="demo-legend-checkpoint"></i>"Checkpoint"</span>
                    </div>
                </div>
                <LineChart label="Immersion over time" points=visible options=line_options />
                <div class="demo-chart-shape">
                    <Checkbox label="Step line" checked=shape
                        on_change=Callback::new(move |checked| shape.set(checked)) />
                </div>
            </Section>
            <Section title="Day-to-day change" description="Hours gained or lost compared with the previous day">
                <ColumnChart label="Day-to-day change" points=delta options=column_options />
            </Section>
        </div>
    }
}

fn log_rows() -> Vec<LogEntry> {
    [
        (
            "reading",
            "Reading session synced",
            "42 minutes recorded from a web reader.",
            "18:42",
            "Immersion",
            "Miiru",
            Tone::Success,
        ),
        (
            "anki",
            "Anki checkpoint updated",
            "12 new cards and 83 reviews imported.",
            "17:09",
            "Checkpoint",
            "Anki",
            Tone::Info,
        ),
        (
            "metadata",
            "Episode metadata unavailable",
            "The session was saved with its original title.",
            "15:28",
            "Warning",
            "Miiru",
            Tone::Warning,
        ),
        (
            "listening",
            "Listening session synced",
            "1 hour 16 minutes recorded.",
            "13:15",
            "Immersion",
            "Miiru",
            Tone::Success,
        ),
        (
            "goal",
            "Weekly hours goal reached",
            "Your 10-hour immersion target was completed.",
            "11:03",
            "Milestone",
            "Shinchoku",
            Tone::Info,
        ),
        (
            "retry",
            "Import paused",
            "The next sync will retry automatically.",
            "09:36",
            "Error",
            "Anki",
            Tone::Danger,
        ),
    ]
    .into_iter()
    .map(|(key, title, detail, time, category, source, tone)| {
        let mut entry = LogEntry::new(key, title);
        entry.detail = Some(detail.into());
        entry.time = Some(time.into());
        entry.datetime = Some(format!("2026-11-20T{time}:00Z"));
        entry.category = Some(category.into());
        entry.source = Some(source.into());
        entry.tone = tone;
        entry
    })
    .collect()
}

#[component]
pub fn Logs() -> impl IntoView {
    let filter = RwSignal::new("All events".to_owned());
    let entries = Signal::derive(move || {
        let active = filter.read();
        log_rows()
            .into_iter()
            .filter(|row| *active == "All events" || row.source.as_ref() == Some(&*active))
            .collect()
    });
    view! {
        <Section>
            <div class="demo-card-heading">
                <div><h2>"Recent activity"</h2><p>"Example learning events from multiple sources"</p></div>
                <SegmentedPicker name="log-source" label="Source" size=ButtonSize::Small
                    items=vec![
                        PickerItem::new("All events", "All"),
                        PickerItem::new("Anki", "Anki"),
                        PickerItem::new("Shinchoku", "Shinchoku"),
                        PickerItem::new("Miiru", "Miiru"),
                        PickerItem::new("Other", "Other"),
                    ]
                    selected=filter on_change=Callback::new(move |value| filter.set(value)) />
            </div>
            <LogView entries=entries />
        </Section>
    }
}

#[component]
pub fn Counters() -> impl IntoView {
    let total = RwSignal::new(1275.0);
    let review = RwSignal::new(84.6);
    let streak = RwSignal::new(9.0);
    view! {
        <div class="demo-example-stack">
            <div class="ak-grid">
                <Section class="demo-metric" title="Words encountered">
                    <Counter value=total options=CounterOptions { grouping: Some(','), ..Default::default() } />
                </Section>
                <Section class="demo-metric" title="Review accuracy">
                    <Counter value=review options=CounterOptions { decimals: 1, suffix: "%".into(), ..Default::default() } />
                </Section>
                <Section class="demo-metric" title="Current streak">
                    <Counter value=streak options=CounterOptions { minimum_integer_digits: 2, suffix: " d".into(), ..Default::default() } />
                </Section>
            </div>
            <Section title="Change the values" description="Try increasing or decreasing the metrics to see which digits roll.">
                <div class="ak-cluster">
                    <Button on_press=Callback::new(move |_| {
                        total.update(|value| *value += 27.0);
                        review.update(|value| *value = if *value < 99.1 { *value + 0.9 } else { 99.9 });
                        streak.update(|value| *value += 1.0);
                    })>"Increase"</Button>
                    <Button variant=ButtonVariant::Secondary on_press=Callback::new(move |_| {
                        total.update(|value| *value -= 13.0);
                        review.update(|value| *value = (*value - 1.2_f64).max(0.0));
                        streak.update(|value| *value = (*value - 1.0_f64).max(0.0));
                    })>"Decrease"</Button>
                    <Button variant=ButtonVariant::Ghost on_press=Callback::new(move |_| {
                        total.set(0.0); review.set(0.0); streak.set(0.0);
                    })>"Reset"</Button>
                </div>
            </Section>
        </div>
    }
}

#[component]
pub fn Navigation(fragment: RwSignal<String>) -> impl IntoView {
    let items = |group| {
        ["Overview", "Activity", "Learner data"]
            .into_iter()
            .map(move |title| {
                let key = title.to_ascii_lowercase().replace(' ', "-");
                NavItem::new(key.clone(), title, format!("#navigation/{group}/{key}"))
            })
            .collect::<Vec<_>>()
    };
    let selection = move |group| {
        Signal::derive(move || {
            let hash = fragment.read();
            let mut parts = hash.split('/').skip(1);
            match (parts.next(), parts.next()) {
                (Some(active), Some(key @ ("overview" | "activity" | "learner-data")))
                    if active == group =>
                {
                    key.to_owned()
                }
                _ => "overview".into(),
            }
        })
    };
    let sidebar = selection("sidebar");
    let reports = selection("reports");
    let keep_highlight = RwSignal::new(true);
    view! {
        <div class="demo-navigation-grid">
            <Section title="Navigation list" description="A vertical menu with a moving highlight.">
                <NavList label="Example sidebar" items=items("sidebar") current=sidebar
                    persistent_highlight=keep_highlight />
                <Checkbox label="Keep the active highlight" checked=keep_highlight
                    on_change=Callback::new(move |checked| keep_highlight.set(checked)) />
            </Section>
            <Section title="Underline navigation" description="A horizontal menu for changing report pages.">
                <UnderlineNav label="Example reports" items=items("reports") current=reports />
                <p class="demo-nav-preview">{move || match reports.read().as_str() {
                    "activity" => "Recent learning activity",
                    "learner-data" => "Learner data and checkpoints",
                    _ => "Learning overview",
                }}</p>
            </Section>
        </div>
    }
}

#[component]
pub fn Primitives() -> impl IntoView {
    let pinned = RwSignal::new(false);
    let include_reviews = RwSignal::new(true);
    let show_checkpoints = RwSignal::new(false);
    let favorite = RwSignal::new(true);
    let density = RwSignal::new("comfortable".to_owned());
    let volume = RwSignal::new(65.0_f64);
    let progress = RwSignal::new(48.0_f64);
    let spin_paused = RwSignal::new(false);
    let alternate_spinner = SpinnerOptions {
        arc_fraction: 0.22,
        stroke_width: 3.5,
        clockwise: false,
        show_label: true,
        timeline: vec![
            SpinnerStep::new(0.4, 420, 260),
            SpinnerStep::new(0.65, 220, 120),
            SpinnerStep::new(1.0, 300, 260),
        ],
        ..Default::default()
    };
    view! {
        <div class="demo-example-stack">
            <Section title="Buttons and links" description="Accent, neutral, outline, ghost, destructive, and toggle states.">
                <div class="ak-cluster">
                    <Button>"Primary"</Button>
                    <Button variant=ButtonVariant::Secondary>"Secondary"</Button>
                    <Button variant=ButtonVariant::Outline>"Outline"</Button>
                    <Button variant=ButtonVariant::Ghost>"Ghost"</Button>
                    <Button variant=ButtonVariant::Ghost icon=|| super::icon("M12 19V5M5 12h14")>"Add session"</Button>
                    <Button variant=ButtonVariant::Ghost icon=|| super::icon("m12 3 2.8 5.6 6.2.9-4.5 4.4 1.1 6.1-5.6-2.9-5.6 2.9 1.1-6.1L3 9.5l6.2-.9z")
                        accessible_label="Favorite this example" pressed=favorite
                        on_press=Callback::new(move |_| favorite.update(|value| *value = !*value)) />
                    <Button variant=ButtonVariant::Danger>"Delete"</Button>
                    <Button variant=ButtonVariant::Secondary pressed=pinned
                        on_press=Callback::new(move |_| pinned.update(|value| *value = !*value))>
                        "Pin example"
                    </Button>
                    <Button disabled=true>"Disabled"</Button>
                </div>
                <Divider />
                <Link href="https://github.com/kouzan-org/aikyatchi/blob/main/docs/components.md">"Read the component reference"</Link>
            </Section>
            <div class="ak-grid">
                <Section title="Segmented picker" description="Click an option, or drag across the picker and release.">
                    <SegmentedPicker name="demo-density" label="Layout density" selected=density
                        items=vec![
                            PickerItem::new("compact", "Compact"),
                            PickerItem::new("comfortable", "Comfortable"),
                            PickerItem::new("spacious", "Spacious").with_color("var(--ak-secondary)")
                                .with_selected_color("var(--ak-success)"),
                        ]
                        on_change=Callback::new(move |value| density.set(value)) />
                </Section>
                <Section title="Slider">
                    <Slider label="Playback volume" name="volume" value=volume
                        options=SliderOptions { step: Some(5.0), ..Default::default() }
                        on_input=Callback::new(move |value| volume.set(value)) />
                    <output class="demo-slider-value">{move || format!("{}%", volume.get())}</output>
                </Section>
            </div>
            <div class="ak-grid">
                <Section title="Progress bar">
                    <div class="ak-stack">
                        <ProgressBar label="Import progress" value=progress
                            options=ProgressOptions { show_label: true, show_percentage: true, ..Default::default() } />
                        <div class="ak-cluster">
                            <Button variant=ButtonVariant::Secondary size=ButtonSize::Small
                                disabled=Signal::derive(move || progress.get() <= 0.0)
                                on_press=Callback::new(move |_| progress.update(|value| *value = (*value - 20.0).max(0.0)))>
                                "Decrease"
                            </Button>
                            <Button variant=ButtonVariant::Secondary size=ButtonSize::Small
                                disabled=Signal::derive(move || progress.get() >= 100.0)
                                on_press=Callback::new(move |_| progress.update(|value| *value = (*value + 20.0).min(100.0)))>
                                "Increase"
                            </Button>
                        </div>
                    </div>
                </Section>
                <Section title="Loading spinner">
                    <div class="ak-stack">
                        <div class="demo-spinner-examples">
                            <LoadingSpinner label="Loading activity" paused=spin_paused
                                options=SpinnerOptions { show_label: true, ..Default::default() } />
                            <LoadingSpinner label="Syncing sessions" class="demo-spinner-alternate"
                                paused=spin_paused options=alternate_spinner />
                        </div>
                        <div>
                            <Button variant=ButtonVariant::Secondary size=ButtonSize::Small
                                on_press=Callback::new(move |_| spin_paused.update(|value| *value = !*value))>
                                {move || if spin_paused.get() { "Resume spinners" } else { "Pause spinners" }}
                            </Button>
                        </div>
                    </div>
                </Section>
            </div>
            <Section title="Checkboxes">
                <div class="demo-check-options">
                    <Checkbox label="Include reviews" checked=include_reviews
                        on_change=Callback::new(move |checked| include_reviews.set(checked)) />
                    <Checkbox label="Show checkpoints" checked=show_checkpoints
                        on_change=Callback::new(move |checked| show_checkpoints.set(checked)) />
                    <Checkbox label="Favorite this example" checked=favorite
                        icon=|| super::icon("m12 3 2.8 5.6 6.2.9-4.5 4.4 1.1 6.1-5.6-2.9-5.6 2.9 1.1-6.1L3 9.5l6.2-.9z")
                        on_change=Callback::new(move |checked| favorite.set(checked)) />
                    <Checkbox label="Sync in progress" disabled=true />
                </div>
            </Section>
            <div class="ak-grid">
                <Section title="Form fields">
                    <div class="ak-stack">
                        <Field label="Display name" hint="Shown on your profile." hint_id="display-hint">
                            <input class="ak-input" placeholder="Your display name" aria-describedby="display-hint" />
                        </Field>
                        <Field label="Weekly goal">
                            <select class="ak-input"><option>"5 hours"</option><option>"10 hours"</option><option>"20 hours"</option></select>
                        </Field>
                    </div>
                </Section>
                <Section title="Statuses">
                    <div class="ak-stack">
                        <div class="ak-cluster">
                            <Badge tone=Tone::Success>"Synced"</Badge>
                            <Badge tone=Tone::Warning>"Pending"</Badge>
                            <Badge tone=Tone::Danger>"Failed"</Badge>
                        </div>
                        <Notice tone=Tone::Info>"Your next import will appear in Recent activity."</Notice>
                        <EmptyState title="No saved filters" description="Saved filters will appear here." />
                    </div>
                </Section>
            </div>
        </div>
    }
}

#[component]
pub fn Markdown() -> impl IntoView {
    let settings = RwSignal::new(TableOptions {
        striped: true,
        sticky_header: true,
        sticky_row_headers: true,
        min_width: Some("37rem".into()),
        max_height: Some("18rem".into()),
        ..Default::default()
    });
    let captions = RwSignal::new(false);
    let markdown_options = Signal::derive(move || MarkdownOptions {
        table: settings.get(),
        table_label: "Session summary".into(),
        table_row_headers: true,
        visible_table_captions: captions.get(),
        ..Default::default()
    });
    let sessions = [
        (
            "Fri, Nov 20",
            "Listening",
            "Miiru",
            76,
            "Synced",
            Tone::Success,
        ),
        (
            "Thu, Nov 19",
            "Reading",
            "Shinchoku",
            42,
            "Synced",
            Tone::Success,
        ),
        (
            "Wed, Nov 18",
            "Reviews",
            "Anki",
            18,
            "Synced",
            Tone::Success,
        ),
        (
            "Tue, Nov 17",
            "Listening",
            "Miiru",
            54,
            "Pending",
            Tone::Warning,
        ),
        (
            "Mon, Nov 16",
            "Reading",
            "Shinchoku",
            32,
            "Synced",
            Tone::Success,
        ),
        (
            "Sun, Nov 15",
            "Listening",
            "Miiru",
            48,
            "Synced",
            Tone::Success,
        ),
        (
            "Sat, Nov 14",
            "Reviews",
            "Anki",
            14,
            "Synced",
            Tone::Success,
        ),
    ];
    view! {
      <div class="demo-example-stack">
        <Section title="A short learning guide">
            <aikyatchi::Markdown source=include_str!("../guide.md") />
        </Section>
        <Section title="Table styles" description="Try the same table settings on Markdown and native Leptos tables.">
            <div class="demo-table-options">
                <Field label="Table header">
                    <select class="ak-input" on:change=move |event| settings.update(|options| {
                        options.header = match event_target_value(&event).as_str() {
                            "plain" => TableHeader::Plain,
                            "accent" => TableHeader::Accent,
                            _ => TableHeader::Tinted,
                        };
                    })>
                        <option value="tinted">"Tinted"</option><option value="plain">"Plain"</option><option value="accent">"Accent"</option>
                    </select>
                </Field>
                <Field label="Row density">
                    <select class="ak-input" on:change=move |event| settings.update(|options| {
                        options.density = match event_target_value(&event).as_str() {
                            "compact" => TableDensity::Compact,
                            "spacious" => TableDensity::Spacious,
                            _ => TableDensity::Comfortable,
                        };
                    })>
                        <option value="comfortable">"Comfortable"</option><option value="compact">"Compact"</option><option value="spacious">"Spacious"</option>
                    </select>
                </Field>
                <Field label="Cell borders">
                    <select class="ak-input" on:change=move |event| settings.update(|options| {
                        options.borders = match event_target_value(&event).as_str() {
                            "none" => TableBorders::None,
                            "grid" => TableBorders::Grid,
                            _ => TableBorders::Rows,
                        };
                    })>
                        <option value="rows">"Rows"</option><option value="none">"None"</option><option value="grid">"Grid"</option>
                    </select>
                </Field>
            </div>
            <details class="demo-table-settings">
                <summary>"More table settings"</summary>
                <div class="demo-check-options">
                    <Checkbox label="Striped rows" checked=Signal::derive(move || settings.read().striped)
                        on_change=Callback::new(move |checked| settings.update(|options| options.striped = checked)) />
                    <Checkbox label="Highlight on hover" checked=Signal::derive(move || settings.read().hover_rows)
                        on_change=Callback::new(move |checked| settings.update(|options| options.hover_rows = checked)) />
                    <Checkbox label="Sticky heading" checked=Signal::derive(move || settings.read().sticky_header)
                        on_change=Callback::new(move |checked| settings.update(|options| options.sticky_header = checked)) />
                    <Checkbox label="Sticky first column" checked=Signal::derive(move || settings.read().sticky_row_headers)
                        on_change=Callback::new(move |checked| settings.update(|options| options.sticky_row_headers = checked)) />
                    <Checkbox label="Outer border" checked=Signal::derive(move || settings.read().framed)
                        on_change=Callback::new(move |checked| settings.update(|options| options.framed = checked)) />
                    <Checkbox label="Minimum width" checked=Signal::derive(move || settings.read().min_width.is_some())
                        on_change=Callback::new(move |checked: bool| settings.update(|options| options.min_width = checked.then(|| "37rem".into()))) />
                    <Checkbox label="Limit height" checked=Signal::derive(move || settings.read().max_height.is_some())
                        on_change=Callback::new(move |checked: bool| settings.update(|options| options.max_height = checked.then(|| "18rem".into()))) />
                    <Checkbox label="Show Markdown caption" checked=captions
                        on_change=Callback::new(move |checked| captions.set(checked)) />
                </div>
            </details>
            <h3>"Markdown table"</h3>
            <aikyatchi::Markdown options=markdown_options source="| Activity | Source | Duration |\n| --- | --- | ---: |\n| Listening | Miiru | 76 min |\n| Reading | Shinchoku | 42 min |\n| Reviews | Anki | 18 min |" />
            <h3>"Leptos table with status badges"</h3>
            <Table label="Weekly learning activity" options=settings
                head=|| view! {
                    <tr>
                        <th scope="col">"Date"</th>
                        <th scope="col">"Activity"</th>
                        <th scope="col">"Source"</th>
                        <th scope="col" data-align="end">"Duration"</th>
                        <th scope="col">"Status"</th>
                    </tr>
                }
                foot=|| view! {
                    <tr><th scope="row" colspan="3">"Total"</th><td data-align="end">"4 h 44 m"</td><td></td></tr>
                }>
                {sessions.into_iter().map(|(date, activity, source, minutes, status, tone)| view! {
                    <tr>
                        <th scope="row" data-nowrap="">{date}</th>
                        <td>{activity}</td>
                        <td>{source}</td>
                        <td data-align="end" data-nowrap="">{format!("{minutes} min")}</td>
                        <td><Badge tone=tone>{status}</Badge></td>
                    </tr>
                }).collect_view()}
            </Table>
        </Section>
      </div>
    }
}
