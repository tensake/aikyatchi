#![cfg(feature = "ssr")]

use aikyatchi::*;
use leptos::{prelude::*, tachys::view::RenderHtml};

fn legacy_theme_value(theme: ThemeId) -> &'static str {
    match theme {
        ThemeId::CatppuccinMocha => "catppuccin",
        _ => theme.key(),
    }
}

#[test]
fn progressive_components_have_usable_server_markup() {
    let owner = Owner::new();
    let html = owner.with(|| {
        view! {
            <ThemeScope theme=ThemeId::CatppuccinMocha>
                <NavList label="Report navigation" current="activity".to_owned()
                    items=vec![NavItem::new("activity", "Activity", "/reports/activity")] />
                <NavActionList label="Playlist">
                    <NavActionItem label="Sample track" current=true on_press=Callback::new(|_| {}) />
                </NavActionList>
                <LineChart label="Reading activity" points=vec![ChartPoint::new("day1", "Monday", 3.0)] />
                <Counter value=12.5 options=CounterOptions { decimals: 1, suffix: " h".into(), ..Default::default() } />
                <form method="post">
                    <ThemeSelector name="theme" selected=ThemeId::CatppuccinMocha
                        themes=ThemeId::MIIRU.to_vec() form_value=legacy_theme_value />
                    <Checkbox label="Include reviews" name="reviews" checked=true />
                    <Button kind=ButtonType::Submit>"Save appearance"</Button>
                </form>
            </ThemeScope>
        }.to_html()
    });
    for expected in [
        "data-ak-theme=\"catppuccin-mocha\"",
        "href=\"/reports/activity\"",
        "aria-current=\"page\"",
        "<div role=\"group\" aria-label=\"Playlist\"",
        "type=\"button\" data-ak-nav-item=\"\" aria-current=\"true\">",
        "class=\"ak-chart-dot\"",
        "View chart data",
        "<caption class=\"ak-visually-hidden\">Reading activity</caption>",
        "scope=\"col\">Category</th>",
        "type=\"checkbox\" name=\"reviews\"",
        "12.5 h",
        "type=\"submit\"",
    ] {
        assert!(html.contains(expected), "missing markup {expected:?}");
    }
    let checked_theme = html
        .split("<input")
        .filter_map(|part| part.split('>').next())
        .find(|input| input.contains("type=\"radio\"") && input.contains("value=\"catppuccin\""))
        .unwrap();
    assert!(checked_theme.contains("checked"));
}

#[test]
fn picker_slider_and_markdown_render_on_the_server() {
    let owner = Owner::new();
    let html = owner.with(|| {
        view! {
            <form method="get">
                <SegmentedPicker label="Range" name="range" selected="14"
                    items=vec![PickerItem::new("7", "7 days"), PickerItem::new("14", "14 days")] />
                <Slider name="volume" label="Volume" value=70.0
                    options=SliderOptions { step: Some(5.0), ..Default::default() } />
            </form>
            <Markdown source="> [!CAUTION]\n> Local data is replaced." />
            <LogView entries=vec![] options=LogOptions { animate: false, ..Default::default() } />
        }
        .to_html()
    });
    let inputs = html
        .split("<input")
        .filter_map(|part| part.split('>').next());
    assert!(inputs.clone().any(|input| input.contains("name=\"range\"")
        && input.contains("value=\"14\"")
        && input.contains("checked")));
    assert!(inputs.clone().any(|input| input.contains("type=\"range\"")
        && input.contains("step=\"5\"")
        && input.contains("value=\"70\"")));
    assert!(html.contains("data-alert=\"caution\""));
    assert!(!html.contains("data-ak-log="));
}

#[test]
fn media_player_components_render_on_the_server() {
    let owner = Owner::new();
    let html = owner.with(|| {
        let segments = vec![
            TimelineSegment::new("intro", "Opening", 0.0, 30.0).with_marked(true),
            TimelineSegment::new("main", "Chapter 1", 30.0, 120.0),
        ];
        let buffered = vec![BufferedRange::new(0.0, 65.0)];
        let single_quality = vec![PlayerQualityOption::new("1080p", "1080p")];
        let multi_quality = vec![
            PlayerQualityOption::new("1080p", "1080p").with_detail("60fps"),
            PlayerQualityOption::new("720p", "720p"),
        ];
        let custom_controls = vec![
            PlayerCustomControl::new("play", "Play", PlayerBarZone::LeftBar),
            PlayerCustomControl::new("volume", "Volume", PlayerBarZone::LeftBar),
            PlayerCustomControl::new("captions", "Captions", PlayerBarZone::RightBar),
            PlayerCustomControl::new("fullscreen", "Fullscreen", PlayerBarZone::RightBar),
            PlayerCustomControl::new("speed", "Speed", PlayerBarZone::SettingsPopover),
            PlayerCustomControl::new("pip", "Picture in picture", PlayerBarZone::Hidden),
        ];
        let layout = PlayerBarLayout::from_controls(&custom_controls);
        let items: Vec<_> = custom_controls
            .iter()
            .map(PlayerCustomControl::to_bar_item)
            .collect();
        let cues = vec![
            PlayerCueItem::new("c1", 10.0, "Opening line").with_secondary_text("Intro"),
        ];
        view! {
            <ThemeScope theme=ThemeId::CatppuccinLatte>
                <PlayerLayout sidebar_open=true sidebar=move || view! {
                    <PlayerCueSidebar title="Transcript" open=true cues=cues.clone()
                        active_key=Some("c1".to_owned()) />
                }>
                <MediaPlayer controls_visible=true auto_hide_ms=5000
                    subtitles=|| view! { <span>"Subtitle line"</span> }
                    feedback=|| view! {
                        <PlayerFeedback state=Some(PlayerFeedbackState::new(1, PlayerFeedbackEvent::Seek(10.0))) />
                    }
                    action_pill=|| view! {
                        <PlayerActionPill label="Skip intro" shortcut="S" visible=true />
                    }
                    notification=|| view! {
                        <PlayerNotification state=Some(PlayerNotificationState::new(1, PlayerNotificationStatus::Success, "Updated").with_detail("Saved")) />
                    }
                    modal=|| view! {
                        <PlayerInfoModal open=true title="Stream info">
                            <p>"AV1 · 1080p"</p>
                        </PlayerInfoModal>
                    }
                    controls=move || {
                        let single_q = single_quality.clone();
                        let multi_q = multi_quality.clone();
                        view! {
                            <PlayerTimeline current_time=42.0 duration=120.0
                                segments=segments.clone() buffered=buffered.clone() buffering=true />
                            <PlayerControlBar
                                left=|| view! {
                                    <PlayerControlGroup>
                                        <PlayerControlButton label="Play" shortcut="Space" />
                                        <PlayerActionButton label="Capture" state=PlayerActionState::Success />
                                        <PlayerVolumeControl volume=0.75 muted=false />
                                    </PlayerControlGroup>
                                    <PlayerControlSeparator />
                                    <PlayerTimeDisplay current_time=42.0 duration=120.0 />
                                }
                                right=move || view! {
                                    <PlayerSettingsPopover open=true qualities=single_q.clone() class="single-q" />
                                    <PlayerSettingsPopover open=true qualities=multi_q.clone()
                                        quality="1080p".to_owned()
                                        toggles=vec![PlayerSettingToggle::new("loop", "Loop playback", true)]
                                        actions=vec![PlayerSettingAction::new("stats", "Playback info").with_shortcut("I")]
                                        class="multi-q" />
                                } />
                        }
                    }>
                    <div class="media-canvas">"Video frame"</div>
                </MediaPlayer>
                </PlayerLayout>
                <PlayerBarCustomizer items=items layout=layout.clone() default_layout=layout />
            </ThemeScope>
        }
        .to_html()
    });

    for expected in [
        "data-ak-player=\"\"",
        "data-pill-align=\"start\"",
        "data-ak-player-bar=\"\"",
        "data-ak-overflow-host=\"\"",
        "data-controls-visible=\"\"",
        "ak-player-subtitles",
        "Subtitle line",
        "data-kind=\"right\"",
        "aria-label=\"Fast forward 10 seconds\"",
        "data-frameless-dock=\"\"",
        "data-auto-hide-ms=\"5000\"",
        "data-auto-dismiss-ms=\"1000\"",
        "ak-player-notification-countdown",
        "aria-label=\"Increase playback speed\"",
        "min=\"0.05\"",
        "max=\"10\"",
        "aria-label=\"Decrease playback speed\"",
        "Skip intro",
        "data-buffering=\"\"",
        "data-marked=\"\"",
        "ak-player-segment-buffer",
        "ak-player-volume-slider",
        "0:42",
        "2:00",
        "Loop playback",
        "Playback info",
        "data-ak-player-customizer=\"\"",
        "data-ak-player-modal=\"\"",
        "data-ak-player-toast=\"\"",
        "data-ak-player-sidebar=\"\"",
        "Opening line",
        "ak-player-action-btn",
        "Updated",
        "Stream info",
        "Reset to defaults",
    ] {
        assert!(
            html.contains(expected),
            "missing player markup {expected:?}"
        );
    }

    // Quality section must only appear when 2+ quality options are provided.
    let single_block = html
        .split("class=\"ak-player-settings single-q\"")
        .nth(1)
        .unwrap()
        .split("class=\"ak-player-settings multi-q\"")
        .next()
        .unwrap();
    assert!(!single_block.contains("data-ak-quality-section"));

    let multi_block = html
        .split("class=\"ak-player-settings multi-q\"")
        .nth(1)
        .unwrap();
    assert!(multi_block.contains("data-ak-quality-section"));
    assert!(multi_block.contains("1080p"));
    assert!(multi_block.contains("720p"));
    assert!(multi_block.contains("data-no-persistent-highlight"));
    assert!(multi_block.contains("aria-pressed=\"true\""));
}

#[test]
fn music_controls_render_track_and_toggle_states_on_the_server() {
    let owner = Owner::new();
    let html = owner.with(|| {
        let action = Callback::new(|()| {});
        let set_number = Callback::new(|_: f64| {});
        view! {
            <MusicPlayerControls track_title="Sample track" current_time=12.0 duration=35.0
                playing=true volume=0.5 shuffle=true buffering=true
                buffered=vec![BufferedRange::new(0.0, 20.0)]
                on_play_toggle=action on_previous=action on_next=action
                on_shuffle_toggle=action on_repeat_toggle=action on_seek=set_number
                on_volume_change=set_number on_mute_toggle=action />
        }
        .to_html()
    });

    for expected in [
        "Sample track",
        "aria-label=\"Pause\"",
        "aria-label=\"Shuffle\" aria-pressed=\"true\"",
        "aria-label=\"Repeat queue\" aria-pressed=\"false\"",
        "aria-valuetext=\"0:12 of 0:35\"",
        "Buffering audio",
        "ak-player-segment-buffer",
    ] {
        assert!(html.contains(expected), "missing markup {expected:?}");
    }
    assert!(!html.contains("data-ak-player-preview"));
}

#[test]
fn chart_series_and_new_controls_render_without_browser_enhancement() {
    let owner = Owner::new();
    let html = owner.with(|| {
        view! {
            <ThemeScope theme=ThemeId::Dark>
                <LineChart label="Activity" points=vec![ChartPoint::new("m", "Monday", 2.0)]
                    series_label="Reading" series=vec![LineSeries::new(
                        "listening", "Listening", vec![ChartPoint::new("t", "Tuesday", 12.0)], "var(--ak-secondary)"
                    )] legend=LegendPlacement::Left />
                <ColumnChart label="Daily change"
                    points=vec![ChartPoint::new("m", "Monday", -3.0), ChartPoint::new("t", "Tuesday", None)]
                    options=ChartOptions { column_entry: ColumnEntry::Staggered, ..Default::default() } />
                <PieChart label="Share" slices=vec![PieSlice::new("m", "Monday", 4.0)]
                    options=PieOptions { hole: 0.65, ..Default::default() } />
                <SearchInput id="search-test" label="Find a title" action="/search" value="sun".to_owned() />
                <Carousel label="Releases" options=CarouselOptions { max_items: Some(1), ..Default::default() }>
                    <a href="/first">"First"</a>
                    <a href="/second">"Second"</a>
                </Carousel>
                <Tooltip id="tooltip-test" text="A little help"><Button>"Help"</Button></Tooltip>
            </ThemeScope>
        }.to_html()
    });
    for expected in [
        "data-legend=\"left\"",
        "scope=\"col\">Listening</th>",
        "scope=\"row\">Tuesday</th>",
        "scope=\"row\">Monday</th>",
        ">No data</td>",
        "data-ak-column-highlight",
        "--ak-column-label-width:",
        "--ak-column-label-height:",
        ">-3</span>",
        "fill-rule=\"evenodd\"",
        "100.0%",
        "action=\"/search\"",
        "name=\"q\"",
        "value=\"sun\"",
        "for=\"search-test\"",
        "href=\"/first\"",
        "id=\"tooltip-test\"",
        "role=\"tooltip\"",
    ] {
        assert!(html.contains(expected), "missing markup {expected:?}");
    }
    assert!(!html.contains("href=\"/second\""));
}

#[test]
fn categorical_forecasts_stay_dashed_after_the_boundary_leaves_the_range() {
    let owner = Owner::new();
    let html = owner.with(|| {
        let points = vec![
            ChartPoint::new("today", "Today", 2.0),
            ChartPoint::new("tomorrow", "Tomorrow", 3.0),
            ChartPoint::new("later", "Later", 4.0),
        ];
        view! {
            <LineChart label="Forecast" points=points.clone()
                series=vec![LineSeries::new("second", "Second", points, "var(--ak-secondary)")]
                options=ChartOptions {
                    projected_after: Some("today".into()),
                    projection_label: Some("Today".into()),
                    ..Default::default()
                }
                range=ChartRangeOptions { initial: Some((1, 2)), ..Default::default() } />
        }
        .to_html()
    });
    assert_eq!(
        html.matches("class=\"ak-chart-line ak-chart-projection\"")
            .count(),
        2
    );
    assert_eq!(html.matches("clip-path:inset(-1% -1% -1% 0%)").count(), 2);
    assert!(!html.contains("class=\"ak-chart-boundary\""));
}

#[test]
fn hierarchical_navigation_and_new_charts_have_server_fallbacks() {
    let owner = Owner::new();
    let html = owner.with(|| {
        let active = NavTreeItem::from(NavItem::new("charts", "Charts", "/charts"))
            .with_children(vec![NavItem::new("radar", "Radar", "/charts/radar").into()]);
        let closed = NavTreeItem::from(NavItem::new("forms", "Forms", "/forms"))
            .with_children(vec![NavItem::new("input", "Input", "/forms/input").into()]);
        let source = "## Setup\n\n### Install\n\n## Setup";
        view! {
            <NavTree label="Navigation" items=vec![active,closed] current="radar" />
            <DocumentationOutline headings=markdown_outline(source,"doc-") />
            <Markdown source=source heading_prefix="doc-" />
            <LineChart label="Range" points=vec![ChartPoint::new("a","April",4.0),ChartPoint::new("m","May",5.0)]
                range=ChartRangeOptions::default() />
            <RadarChart label="Skills" axes=vec![RadarAxis::new("a","Analysis",100.0),RadarAxis::new("b","Build",100.0),RadarAxis::new("c","Care",100.0)]
                series=vec![RadarSeries::new("This month",[("a",57.0),("b",100.0)],"var(--ak-accent)")] />
            <HeatmapChart label="Activity" columns=vec![HeatmapCategory::new("w","Week 1")]
                rows=vec![HeatmapCategory::new("mon","Monday"),HeatmapCategory::new("tue","Tuesday")]
                cells=vec![HeatmapCell::new("w","mon",0.0)] />
        }.to_html()
    });
    for expected in [
        "href=\"/charts/radar\"",
        "aria-current=\"page\"",
        "inert",
        "href=\"#doc-install\"",
        "id=\"doc-setup-2\"",
        "data-ak-chart-range",
        "aria-valuetext=\"April\"",
        "data-ak-data-plot=\"radar\"",
        "Analysis · This month: 57.0",
        "data-ak-data-plot=\"heatmap\"",
        "Week 1 · Monday: 0",
        "Week 1 · Tuesday: No data",
    ] {
        assert!(html.contains(expected), "missing markup {expected:?}");
    }
}
