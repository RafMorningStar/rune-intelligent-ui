use rune::{El, LineCap, Shape, canvas, col, el, row, text};
use rune_parts::live::{Frame, Mark, Series};

use crate::{palette::Pal, style::UI_SMALL};

const HEIGHT: f32 = 154.0;
const AXIS: f32 = 55.0;

pub(super) struct Plot<'a> {
    pub label: &'a str,
    pub x_label: &'a str,
    pub y_label: &'a str,
    pub count: usize,
    pub series: &'a [Series],
    pub selected: Option<usize>,
    pub width: f32,
}

impl Plot<'_> {
    pub fn draw(self, p: &Pal, frame: &mut Frame<'_>) -> El {
        let title = text(self.label)
            .key("plot-title")
            .font(crate::style::UI_MED)
            .color(p.text)
            .wrap();
        let mut root = col()
            .w_full()
            .role("group")
            .label(self.label)
            .gap(8.0)
            .child(title);
        let data: Vec<Vec<Option<f64>>> = self
            .series
            .iter()
            .map(|series| {
                (0..self.count)
                    .map(|index| {
                        frame
                            .evaluate(&series.value, Some(index))
                            .and_then(|v| v.number())
                    })
                    .collect()
            })
            .collect();
        if data.iter().flatten().all(Option::is_none) {
            return root.child(text("Chart data unavailable").font(UI_SMALL).color(p.muted));
        }
        let (low, high) = data
            .iter()
            .flatten()
            .flatten()
            .fold((0.0_f64, 0.0_f64), |(a, b), &n| (a.min(n), b.max(n)));
        let high = if low == high { 1.0 } else { high };
        let norm = low.abs().max(high.abs());
        let lower = low / norm;
        let upper = high / norm;
        let y = |value: f64| ((upper - value / norm) / (upper - lower)) as f32 * HEIGHT;
        let width = (self.width - AXIS).max(16.0);
        let cell = width / self.count as f32;
        let x = |index: usize| cell * (index as f32 + 0.5);
        let colors = [p.accent, p.diff_add, p.warning];
        let axis_labels = [high, (lower + (upper - lower) * 0.5) * norm, low];
        let axis = col()
            .key("y-ticks")
            .w(AXIS)
            .h(HEIGHT)
            .justify_between()
            .pr(6.0)
            .children(
                axis_labels.map(|tick| text(number(tick)).font(UI_SMALL).color(p.muted).wrap()),
            );
        let mut chart = Shape::new();
        for ordinate in [0.0, HEIGHT / 2.0, HEIGHT, y(0.0)] {
            chart = chart.line(
                [0.0, ordinate],
                [width, ordinate],
                1.0,
                LineCap::Butt,
                p.ring,
            );
        }
        if let Some(index) = self.selected.filter(|&index| index < self.count) {
            chart = chart.rect(
                [cell * index as f32, 0.0, cell, HEIGHT],
                p.accent.alpha(0.15),
            );
        }
        let bar_series = self
            .series
            .iter()
            .filter(|series| matches!(series.mark, Mark::Bar))
            .count()
            .max(1);
        let bar_width = cell * 0.78 / bar_series as f32;
        let mut bars = 0;
        for ((series, values), &ink) in self.series.iter().zip(&data).zip(&colors) {
            match series.mark {
                Mark::Bar => {
                    let baseline = y(0.0);
                    let shift = bars as f32 * bar_width - (bar_series as f32 * bar_width / 2.0);
                    for (index, value) in values.iter().enumerate() {
                        if let Some(value) = value {
                            let ordinate = y(*value);
                            chart = chart.rect(
                                [
                                    x(index) + shift,
                                    ordinate.min(baseline),
                                    (bar_width - 0.75).max(0.5),
                                    (ordinate - baseline).abs(),
                                ],
                                ink,
                            );
                        }
                    }
                    bars += 1;
                }
                Mark::Line => {
                    let mut previous = None;
                    let single = values.iter().flatten().count() == 1;
                    for (index, value) in values.iter().enumerate() {
                        let point = value.map(|value| [x(index), y(value)]);
                        if let (Some(before), Some(after)) = (previous, point) {
                            chart = chart.line(before, after, 1.7, LineCap::Round, ink);
                        }
                        if let Some([x, y]) = point
                            && (self.selected == Some(index) || single)
                        {
                            chart = chart.rounded_rect([x - 2.5, y - 2.5, 5.0, 5.0], 2.5, ink);
                        }
                        previous = point;
                    }
                }
            }
        }
        let details = |index: usize| {
            let mut description = format!("{} {}", self.x_label, index);
            for (series, values) in self.series.iter().zip(&data) {
                let value = values[index].map_or_else(|| "Unavailable".to_owned(), number);
                description.push_str(&format!("\n{}  {value}", series.label));
            }
            description
        };
        let field = el()
            .key("plot")
            .size(width, HEIGHT)
            .child(
                canvas(chart)
                    .key("vectors")
                    .size(width, HEIGHT)
                    .inert()
                    .a11y_hidden(),
            )
            .children((0..self.count).map(|index| {
                let label = details(index);
                el().key(format!("point-{index}"))
                    .absolute(cell * index as f32, 0.0)
                    .size(cell, HEIGHT)
                    .hit()
                    .role("img")
                    .label(&label)
                    .help(label)
            }));
        root.push_child(
            text(self.y_label)
                .key("y-label")
                .font(UI_SMALL)
                .color(p.muted)
                .wrap(),
        );
        root.push_child(row().key("plot-and-axis").child(axis).child(field));
        let last = self.count.saturating_sub(1);
        let ticks = if last > 1 {
            vec![0, last / 2, last]
        } else {
            (0..=last).collect()
        };
        let ticks = row()
            .key("x-ticks")
            .ml(AXIS)
            .w(width)
            .justify_between()
            .children(
                ticks
                    .into_iter()
                    .map(|tick| text(tick.to_string()).font(UI_SMALL).color(p.muted)),
            );
        root.push_child(ticks);
        root.push_child(
            text(self.x_label)
                .key("x-label")
                .ml(AXIS)
                .font(UI_SMALL)
                .color(p.muted)
                .wrap(),
        );
        if self.series.len() > 1 {
            root.push_child(row().key("legend").gap(12.0).flex_wrap().children(
                self.series.iter().zip(colors).map(|(series, color)| {
                    row()
                        .gap(5.0)
                        .center_y()
                        .child(el().size(8.0, 8.0).radius(2.0).fill(color).a11y_hidden())
                        .child(text(&series.label).font(UI_SMALL).color(p.text).wrap())
                }),
            ));
        }
        if let Some(index) = self.selected.filter(|&index| index < self.count) {
            root.push_child(
                text(details(index).replace('\n', "  ·  "))
                    .key("selected-point")
                    .font(UI_SMALL)
                    .color(p.text)
                    .wrap(),
            );
        }
        root
    }
}

fn number(n: f64) -> String {
    if n == 0.0 {
        return "0".into();
    }
    if !(0.001..1e6).contains(&n.abs()) {
        return format!("{n:.2e}");
    }
    format!("{n:.4}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}
