use leptos::prelude::*;

#[derive(Clone)]
pub struct NavItem {
    pub key: String,
    pub label: String,
    pub href: String,
    pub icon: Option<fn() -> AnyView>,
}

impl NavItem {
    pub fn new(key: impl Into<String>, label: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            href: href.into(),
            icon: None,
        }
    }

    #[must_use]
    pub fn with_icon(mut self, icon: fn() -> AnyView) -> Self {
        self.icon = Some(icon);
        self
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NavMotion {
    pub follow_hover: bool,
    pub entry_ms: u32,
    pub transition_ms: u32,
}

impl Default for NavMotion {
    fn default() -> Self {
        Self {
            follow_hover: true,
            entry_ms: 125,
            transition_ms: 180,
        }
    }
}

/// Vertical navigation links with a moving pill. Use real hrefs for full-page or client routing.
#[component]
pub fn NavList(
    items: Vec<NavItem>,
    #[prop(into)] current: Signal<String>,
    #[prop(into)] label: String,
    #[prop(optional)] motion: NavMotion,
    /// Keep the active page's background visible while the moving pill is elsewhere.
    #[prop(default = true.into(), into)]
    persistent_highlight: Signal<bool>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    navigation(
        items,
        current,
        label,
        motion,
        class,
        "pill",
        persistent_highlight,
    )
}

/// Horizontal navigation links with a moving underline, for report or settings subpages.
#[component]
pub fn UnderlineNav(
    items: Vec<NavItem>,
    #[prop(into)] current: Signal<String>,
    #[prop(into)] label: String,
    #[prop(optional)] motion: NavMotion,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    navigation(
        items,
        current,
        label,
        motion,
        class,
        "underline",
        true.into(),
    )
}

fn navigation(
    items: Vec<NavItem>,
    current: Signal<String>,
    label: String,
    motion: NavMotion,
    class: String,
    variant: &'static str,
    persistent_highlight: Signal<bool>,
) -> impl IntoView {
    let items = items
        .into_iter()
        .map(|item| {
            view! {
                <li>
                    <a href=item.href draggable="false" data-ak-nav-item=""
                        aria-current=move || (current.read().as_str() == item.key).then_some("page")>
                        {item.icon.map(|icon| view! {
                            <span class="ak-nav-icon" aria-hidden="true">{icon()}</span>
                        })}
                        <span>{item.label}</span>
                    </a>
                </li>
            }
        })
        .collect_view();
    view! {
        <nav aria-label=label class=format!("ak-nav {class}") data-ak-nav=variant
            data-follow-hover=motion.follow_hover.to_string()
            data-no-persistent-highlight=move || (!persistent_highlight.get()).then_some("")
            style:--ak-nav-enter=format!("{}ms", motion.entry_ms)
            style:--ak-nav-duration=format!("{}ms", motion.transition_ms)>
            <ul>{items}</ul>
        </nav>
    }
}
