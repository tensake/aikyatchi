use leptos::{ev::MouseEvent, prelude::*};

/// Appearance of a button. Hover, focus and disabled states apply to every variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Outline,
    Ghost,
    Danger,
}

impl ButtonVariant {
    fn name(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Danger => "danger",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonType {
    #[default]
    Button,
    Submit,
    Reset,
}

impl ButtonType {
    fn name(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Submit => "submit",
            Self::Reset => "reset",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl ButtonSize {
    fn name(self) -> &'static str {
        match self {
            Self::Small => "sm",
            Self::Medium => "md",
            Self::Large => "lg",
        }
    }
}

/// A native button. Set `pressed` for a toggle and `disabled` for unavailable actions.
#[component]
pub fn Button(
    children: Children,
    #[prop(optional)] variant: ButtonVariant,
    #[prop(optional)] size: ButtonSize,
    #[prop(optional)] kind: ButtonType,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] pressed: Option<Signal<bool>>,
    #[prop(optional)] on_press: Option<Callback<MouseEvent>>,
    #[prop(optional, into)] accessible_label: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <button type=kind.name() class=format!("ak-button {class}")
            data-variant=variant.name() data-size=size.name()
            disabled=move || disabled.get()
            aria-label=accessible_label
            aria-pressed=move || pressed.map(|value| if value.get() { "true" } else { "false" })
            on:click=move |event| { if let Some(callback) = on_press { callback.run(event); } }>
            {children()}
        </button>
    }
}

/// An ordinary anchor with a subtle underline on hover and focus.
#[component]
pub fn Link(
    #[prop(into)] href: Signal<String>,
    children: Children,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! { <a href=move || href.get() class=format!("ak-link {class}")>{children()}</a> }
}

#[component]
pub fn Divider(#[prop(optional, into)] class: String) -> impl IntoView {
    view! { <hr class=format!("ak-divider {class}") /> }
}

/// A section with optional heading and description. Apps can supply their own heading via children.
#[component]
pub fn Section(
    children: Children,
    #[prop(optional, into)] title: Option<String>,
    #[prop(optional, into)] description: Option<String>,
    #[prop(optional)] flush: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <section class=format!("ak-section {class}") data-flush=flush.then_some("")>
            {(title.is_some() || description.is_some()).then(|| view! {
                <header class="ak-section-header">
                    {title.map(|text| view! { <h2>{text}</h2> })}
                    {description.map(|text| view! { <p>{text}</p> })}
                </header>
            })}
            {children()}
        </section>
    }
}

/// Semantic tone shared by notices, badges and log entries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tone {
    #[default]
    Neutral,
    Info,
    Success,
    Warning,
    Danger,
}

impl Tone {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
        }
    }
}

#[component]
pub fn Badge(
    children: Children,
    #[prop(optional)] tone: Tone,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! { <span class=format!("ak-badge {class}") data-tone=tone.name()>{children()}</span> }
}

/// An inline message. Use `announce` for status updates triggered by an action.
#[component]
pub fn Notice(
    children: Children,
    #[prop(optional)] tone: Tone,
    #[prop(optional)] announce: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <div class=format!("ak-notice {class}") data-tone=tone.name()
            role=announce.then_some("status")>{children()}</div>
    }
}

/// Label a single form control and optionally provide a hint. The app supplies the native input.
#[component]
pub fn Field(
    #[prop(into)] label: String,
    children: Children,
    #[prop(optional, into)] hint: Option<String>,
    #[prop(optional, into)] hint_id: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <div class=format!("ak-field {class}")>
            <label class="ak-field-label">
                <span>{label}</span>
                {children()}
            </label>
            {hint.map(|text| view! { <small id=hint_id>{text}</small> })}
        </div>
    }
}

#[component]
pub fn EmptyState(
    #[prop(into)] title: String,
    #[prop(optional, into)] description: Option<String>,
    #[prop(optional)] children: Option<Children>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <div class=format!("ak-empty {class}")>
            <strong>{title}</strong>
            {description.map(|text| view! { <p>{text}</p> })}
            {children.map(|content| content())}
        </div>
    }
}
