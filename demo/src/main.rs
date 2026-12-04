mod examples;
mod music;

use aikyatchi::*;
use leptos::prelude::*;

const THEMES_STORAGE: &str = "aikyatchi-demo-theme";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Charts,
    Line,
    Columns,
    Pie,
    Radar,
    Heatmap,
    Markdown,
    Logs,
    Counters,
    Navigation,
    Primitives,
    Player,
    Themes,
    StyleGuide,
}

impl Page {
    const ALL: [Self; 9] = [
        Self::Charts,
        Self::Markdown,
        Self::Logs,
        Self::Counters,
        Self::Navigation,
        Self::Primitives,
        Self::Player,
        Self::Themes,
        Self::StyleGuide,
    ];

    fn key(self) -> &'static str {
        match self {
            Self::Charts => "charts",
            Self::Line => "charts/line",
            Self::Columns => "charts/columns",
            Self::Pie => "charts/pie",
            Self::Radar => "charts/radar",
            Self::Heatmap => "charts/heatmap",
            Self::Markdown => "markdown",
            Self::Logs => "logs",
            Self::Counters => "counters",
            Self::Navigation => "navigation",
            Self::Primitives => "primitives",
            Self::Player => "player",
            Self::Themes => "themes",
            Self::StyleGuide => "style-guide",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Charts => "Charts",
            Self::Line => "Line and area",
            Self::Columns => "Columns",
            Self::Pie => "Pie and donut",
            Self::Radar => "Radar",
            Self::Heatmap => "Heatmap",
            Self::Markdown => "Markdown",
            Self::Logs => "Log views",
            Self::Counters => "Counters",
            Self::Navigation => "Navigation",
            Self::Primitives => "Primitives",
            Self::Player => "Media player",
            Self::Themes => "Themes",
            Self::StyleGuide => "Style guide",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Charts => "Line and column charts for trends, checkpoints, and daily activity.",
            Self::Line => "Animated trends with a draggable range overview.",
            Self::Columns => "Compare positive and negative day-to-day changes.",
            Self::Pie => "Compare shares of time in a pie or donut.",
            Self::Radar => "Compare several readings on their own axes.",
            Self::Heatmap => "See the rhythm of activity across weeks.",
            Self::Markdown => {
                "Render documentation with styled quotes, alerts, code, and configurable tables."
            }
            Self::Logs => "Compact, readable event streams for dashboards and activity history.",
            Self::Counters => "Animated metrics with independently rolling digits.",
            Self::Navigation => {
                "Moving highlights for sidebars and underlines for report navigation."
            }
            Self::Primitives => {
                "Buttons, links, fields, and the small pieces that shape a dashboard."
            }
            Self::Player => {
                "Theme-aware media player shell, segmented timeline, controls, overlays, and bar customizer."
            }
            Self::Themes => "Preview palettes and apply them across the entire component library.",
            Self::StyleGuide => "How to compose Aikyatchi interfaces.",
        }
    }

    const CHARTS: [Self; 5] = [
        Self::Line,
        Self::Columns,
        Self::Pie,
        Self::Radar,
        Self::Heatmap,
    ];

    fn from_hash(hash: &str) -> Self {
        let fragment = hash.trim_start_matches('#');
        if let Some(chart) = Self::CHARTS
            .into_iter()
            .find(|chart| chart.key() == fragment)
        {
            return chart;
        }
        let key = hash
            .trim_start_matches('#')
            .split('/')
            .next()
            .unwrap_or_default();
        let key = if key == "tables" { "markdown" } else { key };
        Self::ALL
            .into_iter()
            .find(|page| page.key() == key)
            .unwrap_or(Self::Charts)
    }
}

fn icon(path: &'static str) -> AnyView {
    view! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.65"
            stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d=path />
        </svg>
    }
    .into_any()
}

fn nav_items() -> Vec<NavTreeItem> {
    Page::ALL.into_iter().map(|page| {
        let item = NavItem::new(page.key(), page.title(), format!("#{}", page.key())).with_icon(match page {
            Page::Charts => || icon("M3 4v16h18M6 14l4-4 4 2 6-6"),
            Page::Markdown => || icon("M4 5h16v14H4zM7 14V9l2 2.5L11 9v5M15 10v5m-2-2 2 2 2-2"),
            Page::Logs => || icon("M8 5h12M8 12h12M8 19h12M4 5h.01M4 12h.01M4 19h.01"),
            Page::Counters => || icon("M4 7h3v10M4 17h6M14 8c1-1.5 5-1.7 5 1 0 3-4 4-5 8h6"),
            Page::Navigation => || icon("M3 5h18v14H3zM9 5v14M5.5 9h1M5.5 12h1"),
            Page::Primitives => || icon("M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z"),
            Page::Player => || icon("M4 5h16v14H4zM10 9l5 3-5 3z"),
            Page::StyleGuide => || icon("M4 5h6l2 2 2-2h6v13h-6l-2 2-2-2H4zM12 7v13"),
            Page::Themes => || icon("M12 3a9 9 0 1 0 0 18h1a2 2 0 0 0 1.5-3.3 1 1 0 0 1 .7-1.7h2.3A3.5 3.5 0 0 0 21 12a9 9 0 0 0-9-9zM7 11h.01M10 7h.01M15 8h.01M17 12h.01"),
            _ => unreachable!("child pages have no rail icon"),
        });
        let tree = NavTreeItem::from(item);
        if page == Page::Charts {
            tree.with_children(Page::CHARTS.into_iter().map(|chart| NavTreeItem::from(NavItem::new(
                chart.key(), chart.title(), format!("#{}", chart.key())
            ))).collect())
        } else { tree }
    }).collect()
}

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

#[component]
fn App() -> impl IntoView {
    let fragment = RwSignal::new(window().location().hash().unwrap_or_default());
    let page = Memo::new(move |_| Page::from_hash(&fragment.read()));
    let page_key = Signal::derive(move || page.get().key().to_owned());
    let theme = RwSignal::new(
        storage()
            .and_then(|storage| storage.get_item(THEMES_STORAGE).ok().flatten())
            .and_then(|key| key.parse::<ThemeId>().ok())
            .unwrap_or_default(),
    );

    let listener = window_event_listener(leptos::ev::hashchange, move |_| {
        fragment.set(window().location().hash().unwrap_or_default());
    });
    on_cleanup(move || listener.remove());
    Effect::new(move |_| {
        document().set_title(&format!("{} · Aikyatchi", page.get().title()));
    });

    if let Some(id) = fragment.get_untracked().strip_prefix("#style-guide/") {
        let id = format!("style-guide/{id}");
        request_animation_frame(move || {
            if let Some(heading) = document().get_element_by_id(&id) {
                heading.scroll_into_view();
            }
        });
    }

    view! {
        <ThemeScope theme=theme class="demo-shell">
            <aside class="demo-rail">
                <a href="#charts" class="demo-brand" aria-label="Aikyatchi home">
                    <span class="demo-mark">{icon("m12 3 9 5-9 5-9-5 9-5zM3 12l9 5 9-5M3 16l9 5 9-5")}</span>
                    <span><strong>"aikyatchi"</strong><small>"Leptos UI library"</small></span>
                </a>
                <div class="demo-rail-nav">
                    <p>"Components"</p>
                    <NavTree items=nav_items() current=page_key label="Components" />
                </div>
                <div class="demo-rail-footer">
                    <Link class="demo-docs" href="https://github.com/kouzan-org/aikyatchi/tree/main/docs">
                        <span>{icon("M4 5h6l2 2 2-2h6v13h-6l-2 2-2-2H4zM12 7v13")}</span>
                        "Documentation"
                    </Link>
                </div>
            </aside>
            <div class="demo-workspace">
                <header class="demo-topbar">
                    <div class="demo-breadcrumb"><span>"Component library"</span><span aria-hidden="true">"/"</span>
                        <strong>{move || page.get().title()}</strong>
                    </div>
                    <Link class="demo-theme-shortcut" href="#themes">
                        <span aria-hidden="true"></span>{move || theme.get().label()}
                    </Link>
                </header>
                <main class="demo-main">
                    <header class="demo-page-heading">
                        <h1>{move || page.get().title()}</h1>
                        <p>{move || page.get().description()}</p>
                    </header>
                    {move || match page.get() {
                        Page::Charts | Page::Line => view! { <examples::LineExample /> }.into_any(),
                        Page::Columns => view! { <examples::ColumnsExample /> }.into_any(),
                        Page::Pie => view! { <examples::PieExample /> }.into_any(),
                        Page::Radar => view! { <examples::RadarExample /> }.into_any(),
                        Page::Heatmap => view! { <examples::HeatmapExample /> }.into_any(),
                        Page::Markdown => view! { <examples::Markdown /> }.into_any(),
                        Page::Logs => view! { <examples::Logs /> }.into_any(),
                        Page::Counters => view! { <examples::Counters /> }.into_any(),
                        Page::Navigation => view! { <examples::Navigation fragment=fragment /> }.into_any(),
                        Page::Primitives => view! { <examples::Primitives /> }.into_any(),
                        Page::Player => view! { <examples::Player /> }.into_any(),
                        Page::StyleGuide => {
                            const GUIDE: &str = include_str!("../../docs/style-guide.md");
                            let body = GUIDE.split_once('\n').map_or(GUIDE, |(_, body)| body);
                            view! {
                                <div class="demo-doc-layout">
                                    <DocumentationOutline page="Style guide" page_href="#style-guide"
                                        headings=markdown_outline(body, "style-guide/") />
                                    <Section><Markdown source=body heading_prefix="style-guide/" /></Section>
                                </div>
                            }.into_any()
                        }
                        Page::Themes => view! {
                            <ThemeSelector selected=theme name="demo-theme" label="Color palettes"
                                description="Choose a palette to preview every component. Your selection is saved in this browser."
                                on_change=Callback::new(move |value: ThemeId| {
                                    theme.set(value);
                                    if let Some(storage) = storage() {
                                        let _ = storage.set_item(THEMES_STORAGE, value.key());
                                    }
                                }) />
                        }.into_any(),
                    }}
                </main>
            </div>
        </ThemeScope>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
