use aikyatchi::*;
use leptos::{prelude::*, wasm_bindgen::JsCast};

const IMMERSION: [f64; 30] = [
    1.1, 2.2, 1.8, 3.5, 2.2, 2.7, 4.0, 2.6, 4.1, 3.6, 5.2, 3.1, 4.7, 5.3, 3.8, 5.8, 3.8, 4.8, 4.1,
    6.2, 5.6, 7.4, 5.4, 6.1, 8.3, 6.8, 8.8, 8.0, 10.5, 9.6,
];

fn immersion_point(index: usize) -> ChartPoint {
    let day = index + 1;
    let mut point = ChartPoint::new(format!("nov-{day}"), format!("Nov {day}"), IMMERSION[index]);
    if day == 24 {
        point.emphasis_marker = true;
        point.annotation = Some(ChartAnnotation {
            label: "Checkpoint".into(),
            value: 6.1,
        });
        point.detail = Some("Weekly review completed".into());
    }
    point
}

#[component]
pub fn LineExample() -> impl IntoView {
    let days = RwSignal::new(14_usize);
    let ranges = [7, 14, 30]
        .into_iter()
        .map(|range| PickerItem::new(range.to_string(), format!("{range} days")))
        .collect::<Vec<_>>();
    let visible = Signal::derive(move || (30 - days.get()..30).map(immersion_point).collect());
    let total = Signal::derive(move || IMMERSION[30 - days.get()..].iter().sum::<f64>());
    let shape = RwSignal::new(false);
    let projection = RwSignal::new(false);
    let line_options = Signal::derive(move || ChartOptions {
        annotation_snap_px: 14,
        projection_label: Some("Today".into()),
        projected_after: projection.get().then(|| "nov-26".into()),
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
    let reading = Signal::derive(move || {
        vec![LineSeries::new(
            "reading",
            "Reading",
            (30 - days.get()..30)
                .map(|index| {
                    let day = index + 1;
                    ChartPoint::new(
                        format!("nov-{day}"),
                        format!("Nov {day}"),
                        (day % 12 != 0)
                            .then(|| IMMERSION[index] * (0.24 + (index % 4) as f64 * 0.12)),
                    )
                })
                .collect(),
            "var(--ak-secondary)",
        )]
    });
    let legend = RwSignal::new(String::from("bottom"));
    let legend_position = Signal::derive(move || match legend.read().as_str() {
        "top" => LegendPlacement::Top,
        "left" => LegendPlacement::Left,
        "right" => LegendPlacement::Right,
        _ => LegendPlacement::Bottom,
    });
    view! {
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
                        <span>"Total in preset"</span>
                    </div>
                </div>
                <LineChart label="Immersion over time" points=visible options=line_options series=reading
                    series_label="Total immersion" legend=legend_position range=ChartRangeOptions { minimum_points: 4, ..Default::default() } />
                <div class="ak-cluster demo-chart-shape">
                    <SegmentedPicker name="chart-legend" label="Legend position" size=ButtonSize::Small
                        items=vec![PickerItem::new("bottom", "Bottom"), PickerItem::new("top", "Top"),
                            PickerItem::new("left", "Left"), PickerItem::new("right", "Right")]
                        selected=legend on_change=Callback::new(move |value| legend.set(value)) />
                    <Checkbox label="Show projection" checked=projection on_change=Callback::new(move |value| projection.set(value)) />
                    <Checkbox label="Step line" checked=shape
                        on_change=Callback::new(move |checked| shape.set(checked)) />
                </div>
            </Section>
    }
}

#[component]
pub fn ColumnsExample() -> impl IntoView {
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
    let staggered_options = ChartOptions {
        column_entry: ColumnEntry::Staggered,
        entry_ms: 720,
        ..column_options.clone()
    };
    let staggered_points = delta.clone();
    view! {
            <Section title="Day-to-day change" description="Hours gained or lost compared with the previous day">
                <ColumnChart label="Day-to-day change" points=delta options=column_options />
                <ColumnChart label="Staggered entry" points=staggered_points options=staggered_options />
            </Section>
    }
}

#[component]
pub fn PieExample() -> impl IntoView {
    let donut = RwSignal::new(true);
    let pie_options = Signal::derive(move || PieOptions {
        hole: if donut.get() { 0.62 } else { 0.0 },
        unit: " h".into(),
        ..Default::default()
    });
    let mut listening = PieSlice::new("listening", "Listening", 26.5);
    listening.detail = Some("Podcasts and shows".into());
    let mut read = PieSlice::new("reading", "Reading", 14.0);
    read.symbol = LegendSymbol::Square;
    let slices = vec![listening, read, PieSlice::new("review", "Review", 6.5)];
    view! {
            <Section title="Immersion by activity">
                <Checkbox label="Donut chart" checked=donut on_change=Callback::new(move |checked| donut.set(checked)) />
                <PieChart label="Immersion by activity" slices=slices options=pie_options />
            </Section>
    }
}

#[component]
pub fn RadarExample() -> impl IntoView {
    let axes = [
        ("reading", "Reading"),
        ("listening", "Listening"),
        ("recall", "Recall"),
        ("writing", "Writing"),
        ("speaking", "Speaking"),
        ("review", "Review"),
    ]
    .map(|(key, label)| RadarAxis::new(key, label, 100.0))
    .to_vec();
    let series = vec![
        RadarSeries::new(
            "This month",
            [
                ("reading", 82.0),
                ("listening", 94.0),
                ("recall", 69.0),
                ("writing", 55.0),
                ("speaking", 74.0),
                ("review", 88.0),
            ],
            "var(--ak-accent)",
        ),
        RadarSeries::new(
            "Last month",
            [
                ("reading", 68.0),
                ("listening", 82.0),
                ("recall", 61.0),
                ("writing", 46.0),
                ("speaking", 60.0),
                ("review", 71.0),
            ],
            "var(--ak-success)",
        ),
    ];
    view! {
        <Section title="Practice balance" description="Compare scores out of 100 across six activities.">
            <RadarChart label="Practice balance by month" axes=axes series=series />
        </Section>
    }
}

#[component]
pub fn HeatmapExample() -> impl IntoView {
    let columns = (0..22)
        .map(|week| HeatmapCategory::new(week.to_string(), format!("W{}", week + 1)))
        .collect::<Vec<_>>();
    let rows = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
        .into_iter()
        .map(|day| HeatmapCategory::new(day, day))
        .collect::<Vec<_>>();
    let cells = columns
        .iter()
        .enumerate()
        .flat_map(|(week, column)| {
            rows.iter().enumerate().filter_map(move |(day, row)| {
                let n = (week * 23 + day * 11 + week * day * 13) % 41;
                (n % 11 != 0).then(|| {
                    HeatmapCell::new(
                        column.key.clone(),
                        row.key.clone(),
                        if n < 7 {
                            0.0
                        } else {
                            (n * 3 + week).min(125) as f64
                        },
                    )
                })
            })
        })
        .collect::<Vec<_>>();
    view! {
        <Section title="Study calendar" description="Minutes studied by weekday over 22 weeks.">
            <HeatmapChart label="Study minutes by week and weekday" columns=columns rows=rows cells=cells
                options=HeatmapOptions { minimum: Some(0.0), maximum: Some(125.0), unit: " min".into(), ..Default::default() } />
        </Section>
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
    let search_query = RwSignal::new(String::new());
    let pinned_tip = RwSignal::new(false);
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
                <Link href="https://github.com/tensake/aikyatchi/blob/main/docs/components.md">"Read the component reference"</Link>
            </Section>
            <Section title="Search">
                <SearchInput id="demo-library-search" label="Search the sample library" action="?view=library"
                    options=SearchOptions { storage_key: "aikyatchi.demo.search".into(), placeholder: "Search songs and albums".into(), ..Default::default() }
                    on_search=Callback::new(move |query| search_query.set(query)) />
                <p role="status">{move || (!search_query.read().is_empty()).then(|| format!("Searched for {}", search_query.get()))}</p>
            </Section>
            <Section title="Singles and EPs">
                <Carousel label="Singles and EPs" options=CarouselOptions { max_visible: 4, ..Default::default() }>
                    <ReleaseSample name="Sunroom" artist="Tess Vale" format="Single" />
                    <ReleaseSample name="Window Rain" artist="Mori Fields" format="EP" />
                    <ReleaseSample name="Blue Hour" artist="Tess Vale" format="Single" />
                    <ReleaseSample name="Last Train Home" artist="Jun Harbor" format="EP" />
                    <ReleaseSample name="Paper Lanterns" artist="Mori Fields" format="Single" />
                    <ReleaseSample name="Coastal Signals" artist="Jun Harbor" format="EP" />
                </Carousel>
            </Section>
            <Section title="Tooltips">
                <div class="ak-cluster">
                    <Tooltip id="demo-tooltip-basic" text="Stored on this device">
                        <Button variant=ButtonVariant::Outline>"Local storage"</Button>
                    </Tooltip>
                    <Tooltip id="demo-tooltip-timed" text="This hint closes after two seconds."
                        options=TooltipOptions { dismiss: TooltipDismiss::After(2000), placement: TooltipPlacement::Bottom, ..Default::default() }>
                        <Button variant=ButtonVariant::Outline>"Timed hint"</Button>
                    </Tooltip>
                    <Tooltip id="demo-tooltip-actions" text="Keep this release in your library."
                        options=TooltipOptions { dismiss: TooltipDismiss::CloseButton, open_on_click: true, ..Default::default() }
                        content=ToChildren::to_children(move || view! {
                            <Button size=ButtonSize::Small pressed=pinned_tip on_press=Callback::new(move |_| pinned_tip.update(|saved| *saved = !*saved))>
                                {move || if pinned_tip.get() { "Saved" } else { "Save release" }}
                            </Button>
                        })>
                        <Button variant=ButtonVariant::Outline>"Release actions"</Button>
                    </Tooltip>
                </div>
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
                        <aikyatchi::Markdown source="> [!NOTE]\n> Your next import will appear in Recent activity." />
                        <EmptyState title="No saved filters" description="Saved filters will appear here." />
                    </div>
                </Section>
            </div>
        </div>
    }
}

#[component]
fn ReleaseSample(name: &'static str, artist: &'static str, format: &'static str) -> impl IntoView {
    view! {
        <article class="demo-release">
            <Badge tone=Tone::Info>{format}</Badge>
            <strong>{name}</strong>
            <span>{artist}</span>
        </article>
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

fn player_icon(path: &'static str) -> AnyView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"
            stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d=path />
        </svg>
    }
    .into_any()
}

fn scene_caption(time: f64) -> &'static str {
    if time < 35.0 {
        "Title sequence over early morning coastal fog."
    } else if time < 120.0 {
        "Wide shot of the timber pavilion overlooking the valley."
    } else if time < 205.0 {
        "Inside the workshop: hand-planing cedar joinery."
    } else if time < 250.0 {
        "Warm late-afternoon light crossing the courtyard."
    } else {
        "Closing credits and location notes."
    }
}

fn scene_palette(time: f64) -> (&'static str, &'static str, &'static str) {
    if time < 35.0 {
        (
            "Title sequence",
            "var(--ak-secondary)",
            "M0 64 Q45 48 90 58 T180 50 L180 100 L0 100 Z",
        )
    } else if time < 120.0 {
        (
            "Opening vista",
            "var(--ak-accent)",
            "M0 72 L48 34 L94 62 L132 28 L180 68 L180 100 L0 100 Z",
        )
    } else if time < 205.0 {
        (
            "Studio workshop",
            "var(--ak-success)",
            "M18 82 V38 H74 V82 M96 82 V28 H162 V82",
        )
    } else if time < 250.0 {
        (
            "Evening light",
            "var(--ak-warning)",
            "M0 78 Q90 36 180 74 L180 100 L0 100 Z",
        )
    } else {
        (
            "Credits",
            "var(--ak-secondary)",
            "M34 38 H146 M48 54 H132 M62 70 H118",
        )
    }
}

// A blob keeps the small fixture seekable on static servers without HTTP range support.
async fn sample_video_url() -> Result<String, leptos::wasm_bindgen::JsValue> {
    use wasm_bindgen_futures::JsFuture;
    let response = JsFuture::from(window().fetch_with_str("./player-sample.webm"))
        .await?
        .dyn_into::<web_sys::Response>()?;
    if !response.ok() {
        return Err(response.status().into());
    }
    let blob = JsFuture::from(response.blob()?)
        .await?
        .dyn_into::<web_sys::Blob>()?;
    web_sys::Url::create_object_url_with_blob(&blob)
}

#[component]
pub fn Player() -> impl IntoView {
    let duration = 285.0_f64;
    let initial_time = 22.0;
    let current_time = RwSignal::new(initial_time);
    let video = NodeRef::<leptos::html::Video>::new();
    let playing = RwSignal::new(false);
    let controls_visible = RwSignal::new(true);
    let buffering = RwSignal::new(false);
    let volume = RwSignal::new(0.75_f64);
    let muted = RwSignal::new(false);
    let captions_on = RwSignal::new(true);
    let pip_on = RwSignal::new(false);
    let fullscreen = RwSignal::new(false);
    let settings_open = RwSignal::new(false);
    let speed = RwSignal::new(1.0_f64);
    let multi_quality = RwSignal::new(true);
    let quality = RwSignal::new("1080p".to_owned());
    let loop_playback = RwSignal::new(false);
    let auto_advance = RwSignal::new(true);
    let hover_time = RwSignal::new(None::<f64>);
    let feedback_seq = RwSignal::new(0_u64);
    let feedback = RwSignal::new(None::<PlayerFeedbackState>);
    let last_action = RwSignal::new("Ready — hover the timeline or trigger controls.".to_owned());
    let sample_src = RwSignal::new(None::<String>);
    on_cleanup(move || {
        if let Some(Some(url)) = sample_src.try_get_untracked() {
            let _ = web_sys::Url::revoke_object_url(&url);
        }
    });
    leptos::task::spawn_local(async move {
        match sample_video_url().await {
            Ok(url) => {
                if let Some(Some(url)) = sample_src.try_set(Some(url)) {
                    let _ = web_sys::Url::revoke_object_url(&url);
                }
            }
            Err(_) => {
                last_action.try_set("Could not load the sample video".into());
            }
        }
    });

    let seek = move |time: f64| {
        let time = time.clamp(0.0, duration);
        if let Some(video) = video.get_untracked() {
            video.set_current_time(time);
        }
        current_time.set(time);
    };
    let set_playing = move |next: bool| {
        let Some(video) = video.get_untracked() else {
            return;
        };
        if next {
            match video.play() {
                Ok(promise) => {
                    leptos::task::spawn_local(async move {
                        if let Err(error) = wasm_bindgen_futures::JsFuture::from(promise).await
                            && !error
                                .dyn_ref::<web_sys::DomException>()
                                .is_some_and(|error| error.name() == "AbortError")
                        {
                            last_action.try_set("Could not start the sample video".into());
                        }
                    });
                }
                Err(_) => last_action.set("Could not start the sample video".into()),
            }
        } else {
            let _ = video.pause();
        }
    };
    let toggle_playback = move || {
        if let Some(video) = video.get_untracked() {
            set_playing(video.paused());
        }
    };
    let sync_time = move |_| {
        if let Some(video) = video.get_untracked() {
            current_time.set(video.current_time().min(duration));
        }
    };
    Effect::new(move |_| {
        let (level, silent, looping) = (volume.get(), muted.get(), loop_playback.get());
        if let Some(video) = video.get() {
            video.set_volume(level);
            video.set_muted(silent);
            video.set_loop(looping);
        }
    });

    Effect::new(move |_| {
        let rate = speed.get();
        if let Some(video) = video.get() {
            let set_rate = |rate: f64| {
                js_sys::Reflect::set(video.as_ref(), &"playbackRate".into(), &rate.into())
                    .unwrap_or(false)
            };
            if !set_rate(rate) {
                for fallback in [rate.clamp(0.0625, 16.0), rate.clamp(0.25, 4.0)] {
                    if set_rate(fallback) {
                        break;
                    }
                }
                last_action.set(format!(
                    "Requested {rate}× · browser playback at {}×",
                    video.playback_rate()
                ));
            }
        }
    });

    let toast_seq = RwSignal::new(0_u64);
    let toast_state = RwSignal::new(None::<PlayerNotificationState>);
    let push_feedback = move |event: PlayerFeedbackEvent, note: String| {
        let notice = match &event {
            PlayerFeedbackEvent::Speed(rate) => Some((format!("Speed {rate}×"), None)),
            PlayerFeedbackEvent::Custom { label, detail } => Some((label.clone(), detail.clone())),
            _ => None,
        };
        if let Some((title, detail)) = notice {
            let id = toast_seq.get_untracked() + 1;
            toast_seq.set(id);
            let mut state = PlayerNotificationState::new(id, PlayerNotificationStatus::Info, title);
            state.detail = detail;
            toast_state.set(Some(state));
        } else {
            let id = feedback_seq.get_untracked() + 1;
            feedback_seq.set(id);
            feedback.set(Some(PlayerFeedbackState::new(id, event)));
        }
        last_action.set(note);
    };

    let seek_relative = move |delta: f64| {
        let previous = current_time.get_untracked();
        let next = (previous + delta).clamp(0.0, duration);
        seek(next);
        push_feedback(
            PlayerFeedbackEvent::Seek(next - previous),
            format!("Seeked to {}", format_player_time(next)),
        );
    };

    let segments = vec![
        TimelineSegment::new("intro", "Intro", 0.0, 35.0).with_marked(true),
        TimelineSegment::new("vista", "Opening vista", 35.0, 120.0),
        TimelineSegment::new("workshop", "Studio workshop", 120.0, 205.0),
        TimelineSegment::new("evening", "Evening light", 205.0, 250.0),
        TimelineSegment::new("credits", "Credits", 250.0, duration).with_marked(true),
    ];

    let buffered = vec![
        BufferedRange::new(0.0, 142.0),
        BufferedRange::new(165.0, 232.0),
    ];

    let preview = Signal::derive(move || {
        hover_time
            .get()
            .map(|time| TimelinePreview::new(time).with_caption(scene_caption(time)))
    });

    let custom_controls = vec![
        PlayerCustomControl::new("play", "Play / Pause", PlayerBarZone::LeftBar)
            .with_icon(|| player_icon("M8 5v14l11-7z"))
            .with_shortcut("Space")
            .with_priority(PlayerControlPriority::Primary),
        PlayerCustomControl::new("seek-back", "Seek -10s", PlayerBarZone::LeftBar)
            .with_icon(|| player_icon("M11 6 5 12l6 6M19 6l-6 6 6 6"))
            .with_shortcut("J"),
        PlayerCustomControl::new("seek-forward", "Seek +10s", PlayerBarZone::LeftBar)
            .with_icon(|| player_icon("M13 6l6 6-6 6M5 6l6 6-6 6"))
            .with_shortcut("L"),
        PlayerCustomControl::new("volume", "Volume", PlayerBarZone::LeftBar)
            .with_icon(|| player_icon("M11 5 6 9H3v6h3l5 4zM15.5 8.5a5 5 0 0 1 0 7"))
            .with_shortcut("M"),
        PlayerCustomControl::new("time", "Time readout", PlayerBarZone::LeftBar)
            .with_icon(|| player_icon("M12 7v5l3 2M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z")),
        PlayerCustomControl::new("capture", "Update last card", PlayerBarZone::RightBar)
            .with_icon(|| {
                player_icon("M12 3v12m0 0-4-4m4 4 4-4M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2")
            })
            .with_shortcut("E")
            .with_kind(PlayerControlKind::Stateful),
        PlayerCustomControl::new("transcript", "Transcript sidebar", PlayerBarZone::RightBar)
            .with_icon(|| player_icon("M4 6h16M4 12h10M4 18h12M18 11v8"))
            .with_shortcut("T")
            .with_kind(PlayerControlKind::Toggle),
        PlayerCustomControl::new("captions", "Subtitles", PlayerBarZone::RightBar)
            .with_icon(|| player_icon("M4 6h16v12H4zM8 11h3m2 0h3M8 14h5"))
            .with_shortcut("C")
            .with_kind(PlayerControlKind::Toggle),
        PlayerCustomControl::new("pip", "Picture in picture", PlayerBarZone::RightBar)
            .with_icon(|| player_icon("M3 5h18v14H3zM12 11h7v6h-7z"))
            .with_shortcut("P")
            .with_kind(PlayerControlKind::Toggle),
        PlayerCustomControl::new("fullscreen", "Fullscreen", PlayerBarZone::RightBar)
            .with_priority(PlayerControlPriority::Primary)
            .with_icon(|| player_icon("M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"))
            .with_shortcut("F")
            .with_kind(PlayerControlKind::Toggle),
        PlayerCustomControl::new("speed", "Playback speed", PlayerBarZone::SettingsPopover)
            .with_icon(|| player_icon("M12 12 16 8M4.5 16.5a9 9 0 1 1 15 0")),
        PlayerCustomControl::new("quality", "Quality", PlayerBarZone::SettingsPopover)
            .with_icon(|| player_icon("M4 7h16M4 12h16M4 17h16M8 5v4M16 10v4M11 15v4")),
        PlayerCustomControl::new("loop", "Loop", PlayerBarZone::SettingsPopover)
            .with_icon(|| {
                player_icon(
                    "M17 2l4 4-4 4M3 11V9a4 4 0 0 1 4-4h14M7 22l-4-4 4-4M21 13v2a4 4 0 0 1-4 4H3",
                )
            })
            .with_kind(PlayerControlKind::Toggle),
        PlayerCustomControl::new("bookmark", "Bookmark cue", PlayerBarZone::Hidden)
            .with_icon(|| player_icon("M6 4h12v17l-6-4-6 4z"))
            .with_shortcut("B"),
        PlayerCustomControl::new("theater", "Theater mode", PlayerBarZone::Hidden)
            .with_icon(|| player_icon("M3 6h18v12H3z"))
            .with_kind(PlayerControlKind::Toggle),
        PlayerCustomControl::new("snapshot", "Frame snapshot", PlayerBarZone::Hidden)
            .with_icon(|| {
                player_icon("M4 7h3l2-2h6l2 2h3v12H4zM12 10a3 3 0 1 0 0 6 3 3 0 0 0 0-6z")
            })
            .with_shortcut("K"),
    ];
    let default_layout = PlayerBarLayout::from_controls(&custom_controls);
    let customizer_items: Vec<PlayerBarControlItem> = custom_controls
        .iter()
        .map(PlayerCustomControl::to_bar_item)
        .collect();
    let bar_layout = RwSignal::new(default_layout.clone());
    let theater_on = RwSignal::new(false);
    let sidebar_open = RwSignal::new(false);
    let stream_info_open = RwSignal::new(false);
    let saved_speed = RwSignal::new(None::<f64>);
    let frameless_dock = RwSignal::new(true);
    let capture_state = RwSignal::new(PlayerActionState::Idle);
    let capture_id = RwSignal::new(0_u64);

    let sample_cues = vec![
        PlayerCueItem::new(
            "cue-1",
            4.0,
            "Early morning fog drifts across the coastal ridge.",
        )
        .with_end(18.0)
        .with_secondary_text("Intro"),
        PlayerCueItem::new(
            "cue-2",
            18.0,
            "Title sequence over early morning coastal fog.",
        )
        .with_end(35.0)
        .with_secondary_text("Intro"),
        PlayerCueItem::new(
            "cue-3",
            35.0,
            "Wide shot of the timber pavilion overlooking the valley.",
        )
        .with_end(68.0)
        .with_secondary_text("Opening vista"),
        PlayerCueItem::new(
            "cue-4",
            68.0,
            "Cedar beams weather to silver after three coastal winters.",
        )
        .with_end(96.0)
        .with_secondary_text("Opening vista"),
        PlayerCueItem::new(
            "cue-5",
            96.0,
            "Footsteps along the gravel path toward the main hall.",
        )
        .with_end(120.0)
        .with_secondary_text("Opening vista"),
        PlayerCueItem::new(
            "cue-6",
            120.0,
            "Inside the workshop: hand-planing cedar joinery.",
        )
        .with_end(160.0)
        .with_secondary_text("Studio workshop"),
        PlayerCueItem::new(
            "cue-7",
            160.0,
            "Each mortise is fitted dry before final assembly.",
        )
        .with_end(205.0)
        .with_secondary_text("Studio workshop"),
        PlayerCueItem::new(
            "cue-8",
            205.0,
            "Warm late-afternoon light crossing the courtyard.",
        )
        .with_end(250.0)
        .with_secondary_text("Evening light"),
        PlayerCueItem::new("cue-9", 250.0, "Closing credits and location notes.")
            .with_end(285.0)
            .with_secondary_text("Credits"),
    ];
    let cues_sig = RwSignal::new(sample_cues);
    let active_cue_key = Signal::derive(move || {
        let t = current_time.get();
        cues_sig.with(|list| {
            list.iter()
                .find(|cue| t >= cue.start && cue.end.is_none_or(|end| t < end))
                .or_else(|| list.last())
                .map(|cue| cue.key.clone())
        })
    });
    let cue_row_actions = RwSignal::new(vec![
        PlayerCueAction::new("replay", "Replay cue")
            .with_icon(|| player_icon("M4 12a8 8 0 1 0 2.3-5.6L4 9m0-5v5h5")),
        PlayerCueAction::new("bookmark", "Bookmark cue")
            .with_icon(|| player_icon("M6 4h12v17l-6-4-6 4z")),
    ]);

    let trigger_capture = move |succeed: bool| {
        if capture_state.get_untracked() == PlayerActionState::Pending {
            return;
        }
        let id = toast_seq.get_untracked() + 1;
        toast_seq.set(id);
        let stamp = format_player_time(current_time.get_untracked());
        capture_id.set(id);
        capture_state.set(PlayerActionState::Pending);
        toast_state.set(Some(PlayerNotificationState::new(
            id,
            PlayerNotificationStatus::Pending,
            "Updating...",
        )));
        last_action.set(format!("Updating last card at {stamp}..."));
        set_timeout(
            move || {
                let Some(still_pending) = toast_state
                    .try_with_untracked(|state| state.as_ref().is_some_and(|state| state.id == id))
                else {
                    return;
                };
                if succeed {
                    capture_state.set(PlayerActionState::Success);
                    if still_pending {
                        toast_state.set(Some(
                            PlayerNotificationState::new(
                                id,
                                PlayerNotificationStatus::Success,
                                "Updated",
                            )
                            .with_detail(stamp.clone()),
                        ));
                    }
                    last_action.set(format!("Updated last card at {stamp}"));
                } else {
                    capture_state.set(PlayerActionState::Error);
                    if still_pending {
                        toast_state.set(Some(PlayerNotificationState::new(
                            id,
                            PlayerNotificationStatus::Error,
                            "Update failed",
                        )));
                    }
                    last_action.set("Update failed".into());
                }
                set_timeout(
                    move || {
                        if capture_id.try_get_untracked() == Some(id) {
                            capture_state.set(PlayerActionState::Idle);
                        }
                    },
                    std::time::Duration::from_millis(1600),
                );
            },
            std::time::Duration::from_millis(650),
        );
    };

    let handle_key = move |event: leptos::ev::KeyboardEvent| {
        if event.ctrl_key() || event.meta_key() || event.alt_key() {
            return;
        }
        if let Some(target) = event.target()
            && let Ok(el) =
                leptos::wasm_bindgen::JsCast::dyn_into::<leptos::web_sys::Element>(target)
        {
            let tag = el.tag_name();
            if matches!(tag.as_str(), "INPUT" | "TEXTAREA" | "SELECT") {
                return;
            }
        }
        match event.key().as_str() {
            " " if !event.repeat()
                && !event.target().is_some_and(|target| {
                    target
                        .dyn_ref::<leptos::web_sys::Element>()
                        .is_some_and(|el| {
                            el.closest("button, a, [contenteditable]")
                                .ok()
                                .flatten()
                                .is_some()
                        })
                }) =>
            {
                event.prevent_default();
                toggle_playback();
            }
            "j" | "J" => {
                seek_relative(-10.0);
            }
            "l" | "L" => {
                seek_relative(10.0);
            }
            "m" | "M" => {
                let next = !muted.get_untracked();
                muted.set(next);
                push_feedback(
                    PlayerFeedbackEvent::Volume(volume.get_untracked(), next),
                    if next {
                        "Muted (M)".into()
                    } else {
                        "Unmuted (M)".into()
                    },
                );
            }
            "ArrowUp" | "ArrowDown"
                if event.target().is_some_and(|target| {
                    target
                        .dyn_ref::<leptos::web_sys::Element>()
                        .is_some_and(|el| el.closest("[data-ak-player]").ok().flatten().is_some())
                }) =>
            {
                event.prevent_default();
                let delta = if event.key() == "ArrowUp" {
                    0.05
                } else {
                    -0.05
                };
                let baseline = if muted.get_untracked() {
                    0.0
                } else {
                    volume.get_untracked()
                };
                let next = (baseline + delta).clamp(0.0, 1.0);
                volume.set(next);
                muted.set(false);
                push_feedback(
                    PlayerFeedbackEvent::Volume(next, false),
                    format!("Volume {:.0}%", next * 100.0),
                );
            }
            "p" | "P" if !event.repeat() => pip_on.update(|active| *active = !*active),
            "s" | "S" if current_time.get_untracked() < 35.0 => {
                seek(35.0);
                last_action.set("Skipped intro".into());
            }
            _ => {}
        }
    };
    let key_listener = window_event_listener(leptos::ev::keydown, handle_key);
    on_cleanup(move || key_listener.remove());
    let qualities = Signal::derive(move || {
        let in_settings = bar_layout.read().settings.iter().any(|id| id == "quality");
        if !in_settings {
            return vec![];
        }
        if multi_quality.get() {
            vec![
                PlayerQualityOption::new("2160p", "4K UHD").with_detail("60fps"),
                PlayerQualityOption::new("1080p", "1080p HD").with_detail("60fps"),
                PlayerQualityOption::new("720p", "720p").with_detail("30fps"),
                PlayerQualityOption::new("auto", "Auto"),
            ]
        } else {
            vec![PlayerQualityOption::new("1080p", "1080p HD")]
        }
    });

    let toggles = Signal::derive(move || {
        let mut list = Vec::new();
        let settings_ids = bar_layout.read().settings.clone();
        for id in &settings_ids {
            match id.as_str() {
                "captions" => list.push(
                    PlayerSettingToggle::new("captions", "Subtitles", captions_on.get())
                        .with_description("Overlay captions above dock"),
                ),
                "loop" => list.push(PlayerSettingToggle::new(
                    "loop",
                    "Loop playback",
                    loop_playback.get(),
                )),
                "pip" => list.push(PlayerSettingToggle::new(
                    "pip",
                    "Picture in picture",
                    pip_on.get(),
                )),
                "theater" => list.push(PlayerSettingToggle::new(
                    "theater",
                    "Theater mode",
                    theater_on.get(),
                )),
                _ => {}
            }
        }
        list.push(PlayerSettingToggle::new(
            "advance",
            "Auto-advance",
            auto_advance.get(),
        ));
        list
    });

    let actions_sig = Signal::derive(move || {
        let mut list = vec![
            PlayerSettingAction::new("stats", "Stream info")
                .with_detail("VP9 · 48 kHz")
                .with_shortcut("I"),
            PlayerSettingAction::new("reset-speed", "Reset speed")
                .with_detail("1×")
                .with_shortcut("R"),
        ];
        if bar_layout.read().settings.iter().any(|id| id == "snapshot") {
            list.push(
                PlayerSettingAction::new("snapshot", "Frame snapshot")
                    .with_detail("PNG")
                    .with_shortcut("K"),
            );
        }
        list
    });

    let render_bar_item = move |id: &str| -> AnyView {
        match id {
            "play" => view! {
                <PlayerControlButton
                    label=Signal::derive(move || if playing.get() { "Pause".to_owned() } else { "Play".to_owned() })
                    shortcut="Space"
                    priority=PlayerControlPriority::Primary
                    icon=move || if playing.get() {
                        view! {
                            <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                                <rect x="6" y="5" width="4" height="14" rx="1" />
                                <rect x="14" y="5" width="4" height="14" rx="1" />
                            </svg>
                        }.into_any()
                    } else {
                        view! {
                            <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                                <path d="M7.5 5v14l11.5-7z" />
                            </svg>
                        }.into_any()
                    }
                    on_press=Callback::new(move |_| {
                        toggle_playback();
                    }) />
            }
            .into_any(),
            "seek-back" => view! {
                <PlayerControlButton
                    label="Rewind 10 seconds"
                    tooltip="Seek −10s"
                    shortcut="J"
                    icon=|| player_icon("M11 6 5 12l6 6M19 6l-6 6 6 6")
                    on_press=Callback::new(move |_| {
                        seek_relative(-10.0);
                    }) />
            }
            .into_any(),
            "seek-forward" => view! {
                <PlayerControlButton
                    label="Forward 10 seconds"
                    tooltip="Seek +10s"
                    shortcut="L"
                    icon=|| player_icon("M13 6l6 6-6 6M5 6l6 6-6 6")
                    on_press=Callback::new(move |_| {
                        seek_relative(10.0);
                    }) />
            }
            .into_any(),
            "volume" => view! {
                <PlayerVolumeControl
                    volume=volume
                    muted=muted
                    on_volume_change=Callback::new(move |level| {
                        volume.set(level);
                        if level > 0.0 && muted.get_untracked() {
                            muted.set(false);
                        }
                        last_action.set(format!("Volume {}%", (level * 100.0).round() as u32));
                    })
                    on_mute_toggle=Callback::new(move |_| {
                        let next = !muted.get_untracked();
                        muted.set(next);
                        last_action.set(if next { "Muted".into() } else { "Unmuted".into() });
                    }) />
            }
            .into_any(),
            "capture" => view! {
                <PlayerActionButton
                    label="Update last card"
                    tooltip="Update last card"
                    shortcut="E"
                    state=capture_state
                    icon=|| player_icon("M12 3v12m0 0-4-4m4 4 4-4M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2")
                    on_press=Callback::new(move |_| trigger_capture(true)) />
            }
            .into_any(),
            "transcript" => view! {
                <PlayerControlButton
                    label="Transcript sidebar"
                    shortcut="T"
                    active=sidebar_open
                    icon=|| player_icon("M4 6h16M4 12h10M4 18h12M18 11v8")
                    on_press=Callback::new(move |_| {
                        let next = !sidebar_open.get_untracked();
                        sidebar_open.set(next);
                        last_action.set(if next { "Transcript sidebar opened".into() } else { "Transcript sidebar closed".into() });
                    }) />
            }
            .into_any(),
            "bookmark" => view! {
                <PlayerControlButton
                    label="Bookmark cue"
                    shortcut="B"
                    icon=|| player_icon("M6 4h12v17l-6-4-6 4z")
                    on_press=Callback::new(move |_| {
                        let id = toast_seq.get_untracked() + 1;
                        toast_seq.set(id);
                        let stamp = format_player_time(current_time.get_untracked());
                        toast_state.set(Some(
                            PlayerNotificationState::new(id, PlayerNotificationStatus::Info, "Bookmarked")
                                .with_detail(stamp.clone())
                                .with_auto_dismiss_ms(2400),
                        ));
                        last_action.set(format!("Bookmarked cue at {stamp}"));
                    }) />
            }
            .into_any(),
            "time" => view! {
                <PlayerTimeDisplay current_time=current_time duration=duration />
            }
            .into_any(),
            "captions" => view! {
                <PlayerControlButton
                    label="Subtitles"
                    shortcut="C"
                    active=captions_on
                    icon=|| player_icon("M4 6h16v12H4zM8 11h3m2 0h3M8 14h5")
                    on_press=Callback::new(move |_| {
                        let next = !captions_on.get_untracked();
                        captions_on.set(next);
                        last_action.set(if next { "Subtitles enabled".into() } else { "Subtitles hidden".into() });
                    }) />
            }
            .into_any(),
            "pip" => view! {
                <PlayerControlButton
                    label="Picture in picture"
                    shortcut="P"
                    active=pip_on
                    icon=|| player_icon("M3 5h18v14H3zM12 11h7v6h-7z")
                    on_press=Callback::new(move |_| {
                        let next = !pip_on.get_untracked();
                        pip_on.set(next);
                        last_action.set(if next { "PiP active".into() } else { "PiP closed".into() });
                    }) />
            }
            .into_any(),
            "fullscreen" => view! {
                <PlayerControlButton
                    label="Fullscreen"
                    shortcut="F"
                    priority=PlayerControlPriority::Primary
                    active=fullscreen
                    icon=|| player_icon("M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5")
                    on_press=Callback::new(move |_| fullscreen.update(|fs| *fs = !*fs)) />
            }
            .into_any(),
            "speed" => view! {
                <PlayerControlButton
                    label="Cycle playback speed"
                    tooltip="Playback speed"
                    on_press=Callback::new(move |_| {
                        let next = match speed.get_untracked() {
                            r if r < 0.75 => 1.0,
                            r if r < 1.25 => 1.25,
                            r if r < 1.5 => 1.5,
                            r if r < 2.0 => 2.0,
                            _ => 0.75,
                        };
                        speed.set(next);
                        push_feedback(PlayerFeedbackEvent::Speed(next), format!("Speed {next}×"));
                    })>
                    {move || format!("{}×", speed.get())}
                </PlayerControlButton>
            }
            .into_any(),
            "quality" => view! {
                <PlayerControlButton
                    label="Cycle quality"
                    tooltip="Quality"
                    on_press=Callback::new(move |_| {
                        let next = match quality.get_untracked().as_str() {
                            "2160p" => "1080p",
                            "1080p" => "720p",
                            _ => "2160p",
                        };
                        quality.set(next.to_owned());
                        last_action.set(format!("Quality switched to {next}"));
                    })>
                    {move || quality.get()}
                </PlayerControlButton>
            }
            .into_any(),
            "loop" => view! {
                <PlayerControlButton
                    label="Loop playback"
                    active=loop_playback
                    icon=|| player_icon("M17 2l4 4-4 4M3 11V9a4 4 0 0 1 4-4h14M7 22l-4-4 4-4M21 13v2a4 4 0 0 1-4 4H3")
                    on_press=Callback::new(move |_| {
                        let next = !loop_playback.get_untracked();
                        loop_playback.set(next);
                        last_action.set(if next { "Loop enabled".into() } else { "Loop disabled".into() });
                    }) />
            }
            .into_any(),
            "theater" => view! {
                <PlayerControlButton
                    label="Theater mode"
                    shortcut="T"
                    active=theater_on
                    icon=|| player_icon("M3 6h18v12H3z")
                    on_press=Callback::new(move |_| {
                        let next = !theater_on.get_untracked();
                        theater_on.set(next);
                        last_action.set(if next { "Theater mode on".into() } else { "Theater mode off".into() });
                    }) />
            }
            .into_any(),
            "snapshot" => view! {
                <PlayerControlButton
                    label="Frame snapshot"
                    shortcut="K"
                    icon=|| player_icon("M4 7h3l2-2h6l2 2h3v12H4zM12 10a3 3 0 1 0 0 6 3 3 0 0 0 0-6z")
                    on_press=Callback::new(move |_| {
                        push_feedback(
                            PlayerFeedbackEvent::Custom {
                                label: "Snapshot saved".into(),
                                detail: Some(format_player_time(current_time.get_untracked())),
                            },
                            "Captured frame snapshot".into(),
                        );
                    }) />
            }
            .into_any(),
            _ => ().into_any(),
        }
    };

    let show_pill = Signal::derive(move || current_time.get() < 35.0);

    let segments_sig = RwSignal::new(segments);
    let buffered_sig = RwSignal::new(buffered);

    view! {
        <div class="demo-example-stack">
            <Section title="Interactive media player"
                description="Segmented chapters, buffered ranges, hover preview with thumbnail and caption, buffering thumb morph, collapsible volume, settings popover, hotkey feedback, and synchronized subtitle offset.">
                <div class="demo-player-toolbar">
                    <div class="demo-check-options">
                        <Checkbox label="Controls visible" checked=controls_visible
                            on_change=Callback::new(move |checked| controls_visible.set(checked)) />
                        <Checkbox label="Transparent control dock" checked=frameless_dock
                            on_change=Callback::new(move |checked| frameless_dock.set(checked)) />
                        <Checkbox label="Transcript sidebar" checked=sidebar_open
                            on_change=Callback::new(move |checked| sidebar_open.set(checked)) />
                        <Checkbox label="Simulate buffering" checked=buffering
                            on_change=Callback::new(move |checked| buffering.set(checked)) />
                        <Checkbox label="Multi-quality stream (2+)" checked=multi_quality
                            on_change=Callback::new(move |checked| multi_quality.set(checked)) />
                    </div>
                    <div class="ak-cluster">
                        <Button variant=ButtonVariant::Secondary size=ButtonSize::Small
                            on_press=Callback::new(move |_| trigger_capture(true))>"Capture (success)"</Button>
                        <Button variant=ButtonVariant::Secondary size=ButtonSize::Small
                            on_press=Callback::new(move |_| trigger_capture(false))>"Capture (error)"</Button>
                        <Button variant=ButtonVariant::Secondary size=ButtonSize::Small
                            on_press=Callback::new(move |_| {
                                toggle_playback();
                            })>"Play / Pause"</Button>
                        <Button variant=ButtonVariant::Secondary size=ButtonSize::Small
                            on_press=Callback::new(move |_| {
                                seek_relative(-10.0);
                            })>"Seek −10s"</Button>
                        <Button variant=ButtonVariant::Secondary size=ButtonSize::Small
                            on_press=Callback::new(move |_| {
                                seek_relative(10.0);
                            })>"Seek +10s"</Button>
                        <Button variant=ButtonVariant::Secondary size=ButtonSize::Small
                            on_press=Callback::new(move |_| {
                                let next = if volume.get_untracked() > 0.8 { 0.45 } else { 0.9 };
                                volume.set(next);
                                muted.set(false);
                                push_feedback(
                                    PlayerFeedbackEvent::Volume(next, false),
                                    format!("Volume set to {}%", (next * 100.0).round() as u32),
                                );
                            })>"Show volume"</Button>
                    </div>
                </div>

                <PlayerLayout
                    sidebar_open=sidebar_open
                    sidebar=move || view! {
                        <PlayerCueSidebar
                            title="Transcript"
                            open=sidebar_open
                            cues=cues_sig
                            active_key=active_cue_key
                            row_actions=cue_row_actions
                            on_select=Callback::new(move |cue: PlayerCueItem| {
                                seek(cue.start);
                                last_action.set(format!("Jumped to cue at {}", format_player_time(cue.start)));
                            })
                            on_row_action=Callback::new(move |(cue_key, act_key): (String, String)| {
                                if let Some(cue) = cues_sig.with_untracked(|list| list.iter().find(|c| c.key == cue_key).cloned()) {
                                    if act_key == "replay" {
                                        seek(cue.start);
                                        set_playing(true);
                                        last_action.set(format!("Replaying cue at {}", format_player_time(cue.start)));
                                    } else {
                                        let id = toast_seq.get_untracked() + 1;
                                        toast_seq.set(id);
                                        toast_state.set(Some(
                                            PlayerNotificationState::new(id, PlayerNotificationStatus::Info, "Bookmarked")
                                                .with_detail(format_player_time(cue.start))
                                                .with_auto_dismiss_ms(2400),
                                        ));
                                        last_action.set(format!("Bookmarked cue at {}", format_player_time(cue.start)));
                                    }
                                }
                            })
                            on_close=Callback::new(move |_| sidebar_open.set(false)) />
                    }>
                <MediaPlayer
                    label="Sample documentary player"
                    controls_visible=controls_visible
                    auto_hide_ms=5000
                    frameless_dock=frameless_dock
                    fullscreen=fullscreen
                    on_fullscreen_change=Callback::new(move |active| {
                        fullscreen.set(active);
                        last_action.set(if active {
                            "Entered fullscreen".into()
                        } else {
                            "Exited fullscreen".into()
                        });
                    })
                    pip=pip_on
                    on_pip_change=Callback::new(move |active| {
                        pip_on.set(active);
                        last_action.set(if active {
                            "Picture-in-Picture active".into()
                        } else {
                            "Returned from Picture-in-Picture".into()
                        });
                    })
                    on_key_down=Callback::new(move |event: leptos::ev::KeyboardEvent| {
                        let in_pip = event.target().and_then(|target| target.dyn_into::<web_sys::Node>().ok())
                            .and_then(|node| node.owner_document())
                            .is_some_and(|owner| owner != document());
                        if in_pip {
                            handle_key(event);
                        }
                    })
                    seek_step=5.0
                    hold_speed=2.0
                    on_surface_click=Callback::new(move |_| {
                        toggle_playback();
                    })
                    on_surface_seek=Callback::new(move |delta: f64| {
                        let next = (current_time.get_untracked() + delta).clamp(0.0, duration);
                        seek(next);
                        last_action.set(format!("Seeked to {}", format_player_time(next)));
                    })
                    on_hold_speed=Callback::new(move |active| {
                        if active {
                            if saved_speed.get_untracked().is_none() {
                                saved_speed.set(Some(speed.get_untracked()));
                            }
                            speed.set(2.0);
                            last_action.set("Holding 2× speed".into());
                        } else if let Some(prev) = saved_speed.get_untracked() {
                            saved_speed.set(None);
                            speed.set(prev);
                            last_action.set(format!("Restored {prev}× speed"));
                        }
                    })
                    subtitles=move || view! {
                        {move || captions_on.get().then(|| view! {
                            <span class="demo-player-subtitle">
                                {move || scene_caption(current_time.get())}
                            </span>
                        })}
                    }
                    feedback=move || view! { <PlayerFeedback state=feedback /> }
                    notification=move || view! {
                        <PlayerNotification
                            state=toast_state
                            on_dismiss=Callback::new(move |_| toast_state.set(None)) />
                    }
                    modal=move || view! {
                        <PlayerInfoModal
                            open=stream_info_open
                            title="Stream info"
                            subtitle="Sample documentary stream"
                            on_close=Callback::new(move |_| stream_info_open.set(false))>
                            <dl class="demo-stream-stats">
                                <div><dt>"Video codec"</dt><dd>"VP9"</dd></div>
                                <div><dt>"Resolution"</dt><dd>"640 × 360 · 15 fps"</dd></div>
                                <div><dt>"Audio"</dt><dd>"Opus · 48 kHz · Mono"</dd></div>
                                <div><dt>"Playback rate"</dt><dd>{move || format!("{}×", speed.get())}</dd></div>
                                <div><dt>"Position"</dt><dd>{move || format!("{} / {}", format_player_time(current_time.get()), format_player_time(duration))}</dd></div>
                                <div><dt>"Buffered"</dt><dd>"2 ranges (0:00–2:22, 2:45–3:52)"</dd></div>
                            </dl>
                        </PlayerInfoModal>
                    }
                    action_pill=move || view! {
                        <PlayerActionPill
                            label="Skip intro"
                            detail="0:35"
                            shortcut="S"
                            visible=show_pill
                            icon=|| player_icon("M5 5l8 7-8 7zM15 5v14")
                            on_press=Callback::new(move |_| {
                                seek(35.0);
                                last_action.set("Skipped intro".into());
                            }) />
                    }
                    controls=move || view! {
                        <PlayerTimeline
                            current_time=current_time
                            duration=duration
                            segments=segments_sig
                            buffered=buffered_sig
                            buffering=buffering
                            preview=preview
                            preview_thumbnail=move || view! {
                                {move || {
                                    let t = hover_time.get().unwrap_or_else(|| current_time.get());
                                    let (_, color, path) = scene_palette(t);
                                    view! {
                                        <svg class="demo-thumb-svg" viewBox="0 0 180 100" preserveAspectRatio="xMidYMid slice">
                                            <rect width="180" height="100" fill="var(--ak-bg)" />
                                            <circle cx="138" cy="26" r="12" fill=color opacity="0.28" />
                                            <path d=path fill=color opacity="0.45" stroke=color stroke-width="1.5" />
                                        </svg>
                                    }
                                }}
                            }
                            on_seek=Callback::new(move |time| {
                                seek(time);
                                last_action.set(format!("Scrubbed to {}", format_player_time(time)));
                            })
                            on_hover=Callback::new(move |time| hover_time.set(time)) />

                        <PlayerControlBar
                            left=move || view! {
                                {move || {
                                    let ids = bar_layout.read().left.clone();
                                    ids.into_iter().map(|id| render_bar_item(&id)).collect_view()
                                }}
                            }
                            right=move || view! {
                                {move || {
                                    let ids = bar_layout.read().right.clone();
                                    ids.iter().filter(|id| id.as_str() != "fullscreen")
                                        .map(|id| render_bar_item(id)).collect_view()
                                }}
                                <PlayerControlSeparator />
                                <PlayerControlButton
                                    label="Settings"
                                    shortcut="G"
                                    active=settings_open
                                    settings_trigger=true
                                    icon=|| player_icon("M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z")
                                    on_press=Callback::new(move |_| settings_open.update(|open| *open = !*open)) />

                                <PlayerSettingsPopover
                                    open=settings_open
                                    on_close=Callback::new(move |_| settings_open.set(false))
                                    speed=speed
                                    on_speed_change=Callback::new(move |rate| {
                                        speed.set(rate);
                                        push_feedback(
                                            PlayerFeedbackEvent::Speed(rate),
                                            format!("Playback speed set to {rate}×"),
                                        );
                                    })
                                    qualities=qualities
                                    quality=quality
                                    on_quality_change=Callback::new(move |next: String| {
                                        quality.set(next.clone());
                                        last_action.set(format!("Quality switched to {next}"));
                                    })
                                    toggles=toggles
                                    on_toggle=Callback::new(move |(key, checked): (String, bool)| {
                                        match key.as_str() {
                                            "captions" => captions_on.set(checked),
                                            "loop" => loop_playback.set(checked),
                                            "pip" => pip_on.set(checked),
                                            "theater" => theater_on.set(checked),
                                            "advance" => auto_advance.set(checked),
                                            _ => {}
                                        }
                                        last_action.set(format!("{key}: {}", if checked { "on" } else { "off" }));
                                    })
                                    actions=actions_sig
                                    on_action=Callback::new(move |key: String| {
                                        match key.as_str() {
                                            "reset-speed" => {
                                                speed.set(1.0);
                                                push_feedback(PlayerFeedbackEvent::Speed(1.0), "Speed reset to 1×".into());
                                            }
                                            "snapshot" => {
                                                push_feedback(
                                                    PlayerFeedbackEvent::Custom {
                                                        label: "Snapshot saved".into(),
                                                        detail: Some(format_player_time(current_time.get_untracked())),
                                                    },
                                                    "Captured frame snapshot".into(),
                                                );
                                            }
                                            _ => {
                                                stream_info_open.set(true);
                                                last_action.set("Opened stream info modal".into());
                                            }
                                        }
                                        settings_open.set(false);
                                    }) />
                                {move || bar_layout.read().right.iter().any(|id| id == "fullscreen")
                                    .then(|| render_bar_item("fullscreen"))}
                            } />
                    }>
                    <video node_ref=video src=move || sample_src.get() preload="auto" playsinline
                        tabindex="0" aria-label="Sample documentary"
                        on:loadedmetadata=move |_| seek(initial_time)
                        on:timeupdate=sync_time
                        on:seeked=sync_time
                        on:play=move |_| {
                            playing.set(true);
                            push_feedback(PlayerFeedbackEvent::Play, "Playing".into());
                        }
                        on:pause=move |_| {
                            playing.set(false);
                            if video.get_untracked().is_some_and(|video| !video.ended()) {
                                push_feedback(PlayerFeedbackEvent::Pause, "Paused".into());
                            }
                        }
                        on:ended=move |_| {
                            playing.set(false);
                            last_action.set("Playback ended".into());
                        }
                        on:error=move |_| last_action.set("Could not load the sample video".into()) />
                </MediaPlayer>
                </PlayerLayout>

                <p class="demo-player-status">{move || last_action.get()}</p>
            </Section>

            <Section>
                <PlayerBarCustomizer
                    items=customizer_items
                    layout=bar_layout
                    default_layout=default_layout
                    on_change=Callback::new(move |next| bar_layout.set(next)) />
            </Section>
            <crate::music::MusicDemo />
        </div>
    }
}
