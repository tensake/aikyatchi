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
