use rune::{El, LineCap, Shape, canvas, col, el, row, text};
use rune_parts::live::Tree;

use crate::{palette::Pal, style::UI_SMALL};

const ROW_HEIGHT: f32 = 56.0;
const NODE_HEIGHT: f32 = 30.0;

pub(super) fn draw(
    p: &Pal,
    label: &str,
    tree: &Tree,
    target: Option<f64>,
    steps: Option<f64>,
    width: f32,
) -> El {
    let title = text(label)
        .key("heading")
        .font(UI_SMALL)
        .color(p.text)
        .wrap();
    let view = col()
        .w_full()
        .gap(6.0)
        .role("group")
        .label(label)
        .child(title);
    let mut order = Vec::new();
    inorder(tree.slots(), 0, 0, &mut order);
    if order.is_empty() {
        return view.child(text("Tree is empty").font(UI_SMALL).color(p.muted));
    }
    let path = target.map_or_else(Vec::new, |target| tree.search(target));
    let steps = steps.map_or(path.len(), |steps| {
        steps.clamp(0.0, path.len() as f64) as usize
    });
    let visited = &path[..steps];
    let cell = width / order.len() as f32;
    if cell < 36.0 {
        order.sort_by_key(|&(slot, _, _)| slot);
        return view.children(order.into_iter().map(|(slot, depth, value)| {
            let active = visited.contains(&slot);
            let color = if active { p.accent } else { p.text };
            let relation = if slot == 0 {
                "Root"
            } else if slot % 2 == 1 {
                "Left child"
            } else {
                "Right child"
            };
            row()
                .key(format!("tree-{slot}"))
                .pl(depth as f32 * 9.0)
                .child(
                    text(format!("{relation} · {}", number(value)))
                        .font(UI_SMALL)
                        .color(color),
                )
        }));
    }
    let node_width = (cell - 4.0).min(64.0);
    let mut points = vec![[0.0_f32; 2]; tree.slots().len()];
    for (column, &(slot, depth, _)) in order.iter().enumerate() {
        points[slot] = [
            (column as f32 + 0.5) * cell,
            (depth as f32 + 0.5) * ROW_HEIGHT,
        ];
    }
    let shape = order.iter().filter(|&&(slot, _, _)| slot > 0).fold(
        Shape::new(),
        |shape, &(slot, _, _)| {
            let parent = (slot - 1) / 2;
            let [x0, y0] = points[parent];
            let [x1, y1] = points[slot];
            let ink = if visited.contains(&slot) && visited.contains(&parent) {
                p.accent
            } else {
                p.muted
            };
            shape.line(
                [x0, y0 + NODE_HEIGHT / 2.0],
                [x1, y1 - NODE_HEIGHT / 2.0],
                1.25,
                LineCap::Round,
                ink,
            )
        },
    );
    let height =
        (order.iter().map(|&(_, depth, _)| depth).max().unwrap_or(0) + 1) as f32 * ROW_HEIGHT;
    let edges = canvas(shape)
        .key("edges")
        .absolute(0.0, 0.0)
        .size(width, height)
        .a11y_hidden()
        .inert();
    let nodes = order.into_iter().map(|(slot, _, value)| {
        let [x, y] = points[slot];
        let active = visited.contains(&slot);
        let color = if active { p.accent } else { p.ring };
        let description = if slot == 0 {
            "Root".to_owned()
        } else {
            let parent = tree.slots()[(slot - 1) / 2].unwrap_or_default();
            let side = if slot % 2 == 1 { "Left" } else { "Right" };
            format!("{side} child of {}", number(parent))
        };
        row()
            .key(format!("tree-{slot}"))
            .role("group")
            .label(number(value))
            .description(if active {
                format!("{description}, visited")
            } else {
                description
            })
            .absolute(x - node_width / 2.0, y - NODE_HEIGHT / 2.0)
            .size(node_width, NODE_HEIGHT)
            .center()
            .radius(6.0)
            .fill(p.bg_base)
            .border(if active { 2.0 } else { 1.0 }, color)
            .clip_rounded(6.0)
            .child(
                text(number(value))
                    .font(UI_SMALL)
                    .color(p.text)
                    .a11y_hidden(),
            )
    });
    view.child(
        el().key("diagram")
            .w_full()
            .h(height)
            .child(edges)
            .children(nodes),
    )
}

fn inorder(slots: &[Option<f64>], slot: usize, depth: usize, order: &mut Vec<(usize, usize, f64)>) {
    let Some(Some(value)) = slots.get(slot) else {
        return;
    };
    inorder(slots, 2 * slot + 1, depth + 1, order);
    order.push((slot, depth, *value));
    inorder(slots, 2 * slot + 2, depth + 1, order);
}

fn number(value: f64) -> String {
    let label = value.to_string();
    if label.len() > 8 {
        format!("{value:.2e}")
    } else {
        label
    }
}
