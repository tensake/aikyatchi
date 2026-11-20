use crate::{Table, TableDensity, TableHeader, TableOptions};
use leptos::prelude::*;
use serde::Serialize;
use std::{collections::HashSet, fmt::Write};

const WIDTH: f64 = 1000.0;
const HEIGHT: f64 = 300.0;

#[derive(Clone, Debug, PartialEq)]
pub struct ChartPoint {
    /// Stable identity across updates, such as an ISO date or a database ID.
    pub key: String,
    pub label: String,
    pub axis_label: Option<String>,
    pub value: Option<f64>,
    pub detail: Option<String>,
    pub annotation: Option<ChartAnnotation>,
}

impl ChartPoint {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        value: impl Into<Option<f64>>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            axis_label: None,
            value: value.into(),
            detail: None,
            annotation: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChartAnnotation {
    pub label: String,
    pub value: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LineCurve {
    Straight,
    #[default]
    Smooth,
    Step,
}

#[derive(Clone, Debug)]
pub struct ChartAxis {
    pub title: Option<String>,
    /// Set to zero to hide tick labels and gridlines for this axis.
    pub ticks: u8,
}

#[derive(Clone, Debug)]
pub struct ChartOptions {
    pub x_axis: ChartAxis,
    pub y_axis: ChartAxis,
    /// Explicit bounds clip the plot. Automatic bounds include all finite values and annotations.
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub include_zero: bool,
    pub show_grid: bool,
    /// Draws a distinct zero line when zero is in the Y domain.
    pub show_zero_line: bool,
    pub show_points: bool,
    pub show_fill: bool,
    pub interactive: bool,
    pub show_hover_dot: bool,
    pub show_data_table: bool,
    pub curve: LineCurve,
    /// A CSS color or custom property, such as `var(--ak-secondary)`.
    pub color: String,
    pub annotation_color: String,
    /// Optional separate color for values below zero in a column chart.
    pub negative_color: Option<String>,
    pub column_opacity: f64,
    /// Height of the plot itself in CSS pixels, excluding axes.
    pub height: u16,
    pub line_width: f64,
    /// Fraction of one slot occupied by a column, between 0 and 1.
    pub column_width: f64,
    pub column_radius: f64,
    pub unit: String,
    pub precision: u8,
    /// Optional complete formatter for values and Y-axis ticks, including units.
    pub format_value: Option<fn(f64) -> String>,
    pub entry_ms: u32,
    pub update_ms: u32,
    pub empty_message: String,
}

impl Default for ChartOptions {
    fn default() -> Self {
        Self {
            x_axis: ChartAxis {
                title: None,
                ticks: 7,
            },
            y_axis: ChartAxis {
                title: None,
                ticks: 5,
            },
            minimum: None,
            maximum: None,
            include_zero: true,
            show_grid: true,
            show_zero_line: false,
            show_points: false,
            show_fill: true,
            interactive: true,
            show_hover_dot: true,
            show_data_table: true,
            curve: LineCurve::Smooth,
            color: "var(--ak-accent)".into(),
            annotation_color: "var(--ak-warning)".into(),
            negative_color: None,
            column_opacity: 0.75,
            height: 256,
            line_width: 2.0,
            column_width: 0.68,
            column_radius: 3.0,
            unit: String::new(),
            precision: 2,
            format_value: None,
            entry_ms: 460,
            update_ms: 360,
            empty_message: "No data in this range".into(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Line,
    Column,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Line => "line",
            Self::Column => "column",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
struct Mark {
    key: String,
    label: String,
    #[serde(skip)]
    axis_label: String,
    value: String,
    detail: Option<String>,
    annotation: Option<String>,
    x: f64,
    y: Option<f64>,
    marker: Option<f64>,
    dot: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
struct Frame {
    marks: Vec<Mark>,
    baseline: f64,
    zero_visible: bool,
    width: f64,
    #[serde(skip)]
    ticks: Vec<(f64, String)>,
}

fn finite(value: Option<f64>) -> Option<f64> {
    value.filter(|value| value.is_finite())
}

fn setting(value: f64, fallback: f64, minimum: f64, maximum: f64) -> f64 {
    finite(Some(value))
        .unwrap_or(fallback)
        .clamp(minimum, maximum)
}

fn format_value(value: f64, options: &ChartOptions) -> String {
    if let Some(format) = options.format_value {
        return format(value);
    }
    let precision = options.precision.min(8) as usize;
    let number = format!("{value:.precision$}");
    let number = if precision == 0 {
        &number
    } else {
        number.trim_end_matches('0').trim_end_matches('.')
    };
    let number = if number == "-0" { "0" } else { number };
    format!("{number}{}", options.unit)
}

fn frame(data: &[ChartPoint], options: &ChartOptions, kind: Kind) -> Frame {
    let mut seen = HashSet::new();
    let data = data
        .iter()
        .filter(|point| seen.insert(point.key.as_str()))
        .collect::<Vec<_>>();
    let mut range = if options.include_zero || kind == Kind::Column {
        (0.0_f64, 0.0_f64)
    } else {
        (f64::INFINITY, f64::NEG_INFINITY)
    };
    for point in &data {
        for value in [
            finite(point.value),
            finite(point.annotation.as_ref().map(|item| item.value)),
        ]
        .into_iter()
        .flatten()
        {
            range = (range.0.min(value), range.1.max(value));
        }
    }
    let mut min = finite(options.minimum)
        .or(finite(Some(range.0)))
        .unwrap_or(0.0);
    let mut max = finite(options.maximum)
        .or(finite(Some(range.1)))
        .unwrap_or(1.0);
    if min >= max {
        let margin = (min.abs() * 0.05).max(1.0);
        if options.maximum.is_some() && options.minimum.is_none() {
            min = max - margin;
        } else if options.minimum.is_none() && min < 0.0 {
            min -= margin;
        } else {
            max = min + margin;
        }
    }
    // Normalize first so a domain spanning very large opposite-sign values stays finite.
    let scale = min.abs().max(max.abs()).max(f64::MIN_POSITIVE);
    if !min.is_finite() || !max.is_finite() || min / scale >= max / scale {
        (min, max) = (0.0, 1.0);
    }
    let scale = min.abs().max(max.abs()).max(f64::MIN_POSITIVE);
    let y = |value: f64| {
        let relative = (value.clamp(min, max) / scale - min / scale) / (max / scale - min / scale);
        3.0 + (1.0 - relative.clamp(0.0, 1.0)) * (HEIGHT - 6.0)
    };
    let tick_count = options.y_axis.ticks.min(12);
    let ticks = (0..tick_count)
        .map(|index| {
            let ratio = f64::from(index) / f64::from(tick_count.saturating_sub(1).max(1));
            let value = min * ratio + max * (1.0 - ratio);
            (y(value), format_value(value, options))
        })
        .collect();
    let slot = WIDTH / data.len().max(1) as f64;
    let marks: Vec<_> = data
        .iter()
        .enumerate()
        .map(|(index, point)| {
            let value = finite(point.value);
            let annotation = point
                .annotation
                .as_ref()
                .filter(|item| item.value.is_finite());
            let neighbor_exists = |index: usize| {
                data.get(index)
                    .is_some_and(|item| finite(item.value).is_some())
            };
            let isolated =
                !index.checked_sub(1).is_some_and(neighbor_exists) && !neighbor_exists(index + 1);
            Mark {
                key: point.key.clone(),
                label: point.label.clone(),
                axis_label: point
                    .axis_label
                    .clone()
                    .unwrap_or_else(|| point.label.clone()),
                value: value.map_or_else(|| "No data".into(), |value| format_value(value, options)),
                detail: point.detail.clone(),
                annotation: annotation
                    .map(|item| format!("{} · {}", item.label, format_value(item.value, options))),
                x: slot * (index as f64 + 0.5),
                y: value.map(y),
                marker: annotation.map(|item| y(item.value)),
                dot: kind == Kind::Line && (options.show_points || isolated),
            }
        })
        .collect();
    Frame {
        marks,
        baseline: y(0.0),
        zero_visible: options.show_zero_line && min <= 0.0 && max >= 0.0,
        width: slot * setting(options.column_width, 0.68, 0.0, 1.0),
        ticks,
    }
}

fn paths(frame: &Frame, curve: LineCurve) -> (String, String) {
    let mut stroke = String::new();
    let mut fill = String::new();
    for segment in frame
        .marks
        .split(|mark| mark.y.is_none())
        .filter(|segment| !segment.is_empty())
    {
        let first = &segment[0];
        let mut path = format!("M{},{}", first.x, first.y.unwrap());
        for pair in segment.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            let (ay, by) = (a.y.unwrap(), b.y.unwrap());
            match curve {
                LineCurve::Straight => write!(path, "L{},{}", b.x, by),
                LineCurve::Step => write!(path, "H{}V{}", b.x, by),
                LineCurve::Smooth => {
                    let mid = (a.x + b.x) / 2.0;
                    write!(path, "C{mid},{ay} {mid},{by} {},{by}", b.x)
                }
            }
            .unwrap();
        }
        stroke.push_str(&path);
        write!(fill, "{path}V{}H{}Z", frame.baseline, first.x).unwrap();
    }
    (stroke, fill)
}

/// A line chart with gaps, optional checkpoint annotations and keyboard point inspection.
#[component]
pub fn LineChart(
    #[prop(into)] points: Signal<Vec<ChartPoint>>,
    #[prop(into)] label: String,
    #[prop(optional, into)] description: Option<String>,
    #[prop(optional, into)] options: Signal<ChartOptions>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    chart(points, label, description, options, class, Kind::Line)
}

/// A column chart with support for both positive and negative values.
#[component]
pub fn ColumnChart(
    #[prop(into)] points: Signal<Vec<ChartPoint>>,
    #[prop(into)] label: String,
    #[prop(optional, into)] description: Option<String>,
    #[prop(optional, into)] options: Signal<ChartOptions>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    chart(points, label, description, options, class, Kind::Column)
}

#[derive(Serialize)]
struct ClientFrame<'a> {
    #[serde(flatten)]
    frame: &'a Frame,
    curve: LineCurve,
    fill: bool,
    line_width: f64,
    radius: f64,
    entry_ms: u32,
    update_ms: u32,
    interactive: bool,
    hover_dot: bool,
}

fn chart(
    points: Signal<Vec<ChartPoint>>,
    label: String,
    description: Option<String>,
    options: Signal<ChartOptions>,
    class: String,
    kind: Kind,
) -> AnyView {
    let prepared = Memo::new(move |_| {
        points.with(|points| options.with(|options| frame(points, options, kind)))
    });
    let spec = move || {
        options.with(|options| {
            prepared.with(|frame| {
                serde_json::to_string(&ClientFrame {
                    frame,
                    curve: options.curve,
                    fill: options.show_fill,
                    line_width: setting(options.line_width, 2.0, 0.0, 20.0),
                    radius: setting(options.column_radius, 3.0, 0.0, 30.0),
                    entry_ms: options.entry_ms,
                    update_ms: options.update_ms,
                    interactive: options.interactive,
                    hover_dot: options.show_hover_dot,
                })
                .expect("chart frame is serializable")
            })
        })
    };
    let fallback = move || {
        options.with(|options| prepared.with(|frame| {
        let (line, area) = if kind == Kind::Line { paths(frame, options.curve) } else { (String::new(), String::new()) };
        let line_width = setting(options.line_width, 2.0, 0.0, 20.0);
        let radius = setting(options.column_radius, 3.0, 0.0, 30.0);
        let markers = frame.marks.iter().map(|mark| {
            view! {
                {mark.y.filter(|_| kind == Kind::Column).map(|y| view! {
                    <rect class="ak-chart-column" data-negative=(y > frame.baseline).then_some("") x=mark.x - frame.width / 2.0
                        width=frame.width y=y.min(frame.baseline) height=(y - frame.baseline).abs() rx=radius />
                })}
                {mark.y.filter(|_| mark.dot).map(|y| view! {
                    <circle class="ak-chart-dot" cx=mark.x cy=y r="4" />
                })}
            }
        }).collect_view();
        view! {
            <g>
                {frame.zero_visible.then(|| view! {
                    <path class="ak-chart-baseline" d=format!("M0 {}H1000", frame.baseline) />
                })}
                {(kind == Kind::Line).then(|| view! {
                    {options.show_fill.then(|| view! { <path class="ak-chart-fill" d=area /> })}
                    <path class="ak-chart-line" d=line stroke-width=line_width />
                })}
                {markers}
            </g>
        }
    }))
    };
    let annotations = move || {
        prepared.with(|frame| {
            frame
                .marks
                .iter()
                .filter_map(|mark| {
                    mark.marker.map(|y| view! {
            <span class="ak-chart-annotation" style:left=format!("{}%", mark.x / WIDTH * 100.0)
                style:top=format!("{}%", y / HEIGHT * 100.0)></span>
        })
                })
                .collect_view()
        })
    };
    let y_axis = move || {
        prepared.with(|frame| {
            frame.ticks.iter().map(|(y, label)| view! {
        <span style:inset-block-start=format!("{}%", y / HEIGHT * 100.0)>{label.clone()}</span>
    }).collect_view()
        })
    };
    let x_axis = move || {
        let count = usize::from(options.read().x_axis.ticks.min(12));
        prepared.with(|frame| {
            let count = count.min(frame.marks.len());
            (0..count).map(|index| {
                let mark = &frame.marks[index * (frame.marks.len() - 1) / count.saturating_sub(1).max(1)];
                view! {
                    <span style:left=format!("{}%", mark.x / WIDTH * 100.0)>{mark.axis_label.clone()}</span>
                }
            }).collect_view()
        })
    };
    let table = move || {
        prepared.with(|frame| frame.marks.iter().map(|mark| view! {
        <tr><th scope="row">{mark.label.clone()}</th><td>{mark.value.clone()}</td>
            <td>{mark.annotation.iter().chain(mark.detail.iter()).cloned().collect::<Vec<_>>().join(" · ")}</td></tr>
    }).collect_view())
    };
    let show_table =
        Memo::new(move |_| options.read().show_data_table && !prepared.read().marks.is_empty());
    let label_for_table = label.clone();
    let label_for_plot = label.clone();
    view! {
        <figure class=format!("ak-chart {class}") aria-label=label data-ak-chart=kind.name()
            data-ak-frame=spec
            style:--ak-chart-color=move || options.read().color.clone()
            style:--ak-chart-annotation=move || options.read().annotation_color.clone()
            style:--ak-chart-negative=move || options.read().negative_color.clone()
            style:--ak-chart-column-opacity=move || setting(options.read().column_opacity, 0.75, 0.0, 1.0).to_string()
            style:--ak-chart-height=move || format!("{}px", options.read().height.max(80))>
            {description.map(|text| view! { <figcaption>{text}</figcaption> })}
            <div class="ak-chart-layout">
                {move || options.read().y_axis.title.clone().map(|title| view! { <span class="ak-chart-y-title">{title}</span> })}
                <div class="ak-chart-y-axis" aria-hidden="true">{y_axis}</div>
                <div class="ak-chart-content">
                    <div class="ak-chart-plot" data-ak-plot="" role="group" aria-label=label_for_plot>
                        <svg viewBox="0 0 1000 300" preserveAspectRatio="none" aria-hidden="true">
                            <g class="ak-chart-grid">
                                {move || options.read().show_grid.then(|| prepared.with(|frame| frame.ticks.iter().map(|(y, _)| view! {
                                    <path d=format!("M0 {y}H1000") />
                                }).collect_view()))}
                            </g>
                            <g data-ak-static="">{fallback}</g>
                            <g data-ak-series="" data-ak-owned=""></g>
                        </svg>
                        <div data-ak-static-annotations="" aria-hidden="true">{annotations}</div>
                        <div data-ak-annotations="" data-ak-owned="" aria-hidden="true"></div>
                        <span class="ak-chart-empty">
                            {move || prepared.with(|frame| (!frame.marks.iter().any(|mark| mark.y.is_some() || mark.marker.is_some()))
                                .then(|| options.read().empty_message.clone()))}
                        </span>
                        <div class="ak-chart-guide" data-ak-guide="" hidden></div>
                        {(kind == Kind::Line).then(|| view! {
                            <span class="ak-chart-hover-dot" data-ak-hover-dot="" aria-hidden="true" hidden></span>
                        })}
                        <div class="ak-chart-tooltip" data-ak-tooltip="" data-ak-owned="" aria-hidden="true" hidden></div>
                        <span class="ak-visually-hidden" data-ak-chart-status="" data-ak-owned="" role="status"></span>
                    </div>
                    <div class="ak-chart-x-axis" aria-hidden="true">{x_axis}</div>
                    {move || options.read().x_axis.title.clone().map(|title| view! { <span class="ak-chart-x-title">{title}</span> })}
                </div>
            </div>
            {move || show_table.get().then(|| view! {
                <details class="ak-chart-data">
                    <summary>"View chart data"</summary>
                    <Table label=label_for_table.clone()
                        options=TableOptions { header: TableHeader::Plain, density: TableDensity::Compact, framed: false, ..Default::default() }
                        head=|| view! { <tr><th scope="col">"Category"</th><th scope="col">"Value"</th><th scope="col">"Details"</th></tr> }>
                        {table}
                    </Table>
                </details>
            })}
        </figure>
    }.into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaps_and_annotations_survive_layout() {
        let options = ChartOptions::default();
        let mut missing = ChartPoint::new("b", "B", Some(f64::NAN));
        missing.annotation = Some(ChartAnnotation {
            label: "Checkpoint".into(),
            value: 3.0,
        });
        let data = [
            ChartPoint::new("a", "A", -2.0),
            missing,
            ChartPoint::new("c", "C", 5.0),
        ];
        let layout = frame(&data, &options, Kind::Line);
        assert!(layout.marks[0].y.unwrap() > layout.baseline);
        assert!(layout.marks[1].y.is_none());
        assert!(layout.marks[1].marker.is_some());
        assert_eq!(paths(&layout, LineCurve::Smooth).0.matches('M').count(), 2);
    }

    #[test]
    fn empty_and_extreme_domains_produce_finite_coordinates() {
        let options = ChartOptions::default();
        for values in [
            vec![],
            vec![
                ChartPoint::new("a", "A", -f64::MAX),
                ChartPoint::new("b", "B", f64::MAX),
            ],
        ] {
            let layout = frame(&values, &options, Kind::Column);
            assert!(layout.baseline.is_finite());
            assert!(layout.ticks.iter().all(|(y, _)| y.is_finite()));
            assert!(layout.marks.iter().all(|mark| mark.y.unwrap().is_finite()));
        }
    }
}
