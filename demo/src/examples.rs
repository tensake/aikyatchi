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
        color: "var(--ak-success)".into(),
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
                    <div class="demo-segments" role="group" aria-label="Chart range">
                        {[7, 14, 30].into_iter().map(|range| {
                            view! {
                                <Button size=ButtonSize::Small variant=ButtonVariant::Ghost
                                    pressed=Signal::derive(move || days.get() == range)
                                    on_press=Callback::new(move |_| days.set(range))>
                                    {format!("{range} days")}
                                </Button>
                            }
                        }).collect_view()}
                    </div>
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
                    <label><input type="checkbox" prop:checked=move || shape.get()
                        on:change=move |event| shape.set(event_target_checked(&event)) />"Step line"</label>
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
                <Field label="Source" class="demo-filter">
                    <select class="ak-input" on:change=move |event| filter.set(event_target_value(&event))>
                        <option>"All events"</option><option>"Miiru"</option><option>"Anki"</option>
                        <option>"Shinchoku"</option><option>"Other"</option>
                    </select>
                </Field>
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
    view! {
        <div class="demo-navigation-grid">
            <Section title="Navigation list" description="A vertical menu with a moving highlight.">
                <NavList label="Example sidebar" items=items("sidebar") current=sidebar />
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
    view! {
        <div class="demo-example-stack">
            <Section title="Buttons and links" description="Accent, neutral, outline, ghost, destructive, and toggle states.">
                <div class="ak-cluster">
                    <Button>"Primary"</Button>
                    <Button variant=ButtonVariant::Secondary>"Secondary"</Button>
                    <Button variant=ButtonVariant::Outline>"Outline"</Button>
                    <Button variant=ButtonVariant::Ghost>"Ghost"</Button>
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
