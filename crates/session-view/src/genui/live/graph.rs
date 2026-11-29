use std::collections::BTreeMap;

use rune::{El, LineCap, Shape, canvas, col, el, text};
use rune_parts::live::{Edge, Frame, Value, Vertex};

use crate::{palette::Pal, style::UI_SMALL};

const ROW_HEIGHT: f32 = 72.0;
const NODE_HEIGHT: f32 = 40.0;

/// The graph uses a bounded grid. On narrow panes it becomes an accessible list with connections.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    p: &Pal,
    frame: &mut Frame<'_>,
    label: &str,
    selected: Option<&str>,
    nodes: &[Vertex],
    edges: &[Edge],
    index: Option<usize>,
    width: f32,
    node_control: impl Fn(usize, &Vertex, bool) -> El,
) -> El {
    let visible: Vec<_> = nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| {
            node.when
                .as_ref()
                .is_none_or(|condition| frame.evaluate(condition, index) == Some(Value::Bool(true)))
        })
        .collect();
    let by_id: BTreeMap<_, _> = visible
        .iter()
        .map(|(_, node)| (node.id.as_str(), *node))
        .collect();
    let edges: Vec<_> = edges
        .iter()
        .filter(|edge| {
            edge.when
                .as_ref()
                .is_none_or(|condition| frame.evaluate(condition, index) == Some(Value::Bool(true)))
        })
        .filter_map(|edge| {
            Some((
                *by_id.get(edge.from.as_str())?,
                *by_id.get(edge.to.as_str())?,
            ))
        })
        .collect();
    let columns = nodes.iter().map(|node| node.column).max().unwrap_or(0) + 1;
    let rows = visible.iter().map(|(_, node)| node.row).max().unwrap_or(0) + 1;
    let cell = width / f32::from(columns);
    let node_width = (cell - 12.0).clamp(24.0, 160.0);
    let height = ROW_HEIGHT * f32::from(rows);
    let center = |node: &Vertex| {
        [
            (f32::from(node.column) + 0.5) * cell,
            ROW_HEIGHT * (f32::from(node.row) + 0.5),
        ]
    };
    let list = cell < 102.0;
    let control = |(at, node): (usize, &Vertex)| {
        let linked: Vec<_> = edges
            .iter()
            .filter(|(from, _)| from.id == node.id)
            .map(|(_, to)| to.label.as_str())
            .collect();
        let connections =
            (!linked.is_empty()).then(|| format!("Connects to {}", linked.join(", ")));
        let button = node_control(at, node, selected == Some(&node.id)).key(&node.id);
        if list {
            col()
                .key(format!("node-{}", node.id))
                .w_full()
                .gap(3.0)
                .child(button)
                .children(connections.map(|links| text(links).font(UI_SMALL).color(p.muted).wrap()))
        } else {
            let [x, y] = center(node);
            let button = button
                .absolute(x - node_width / 2.0, y - NODE_HEIGHT / 2.0)
                .size(node_width, NODE_HEIGHT)
                .center()
                .clip_rounded(6.0);
            match connections {
                Some(links) => button.description(links),
                None => button,
            }
        }
    };
    let mut diagram = col().w_full().role("group").label(label).gap(6.0).child(
        text(label)
            .key("heading")
            .font(UI_SMALL)
            .color(p.text)
            .wrap(),
    );
    if visible.is_empty() {
        return diagram.child(text("No visible nodes").font(UI_SMALL).color(p.muted));
    }
    if list {
        return diagram.children(visible.into_iter().map(control));
    }
    let shape = edges.iter().fold(Shape::new(), |shape, (from, to)| {
        let [x, y] = center(from);
        let [tx, ty] = center(to);
        let [dx, dy] = [tx - x, ty - y];
        let length = dx.hypot(dy);
        let [ux, uy] = [dx / length, dy / length];
        let offset =
            ((node_width / 2.0 + 2.0) / ux.abs()).min((NODE_HEIGHT / 2.0 + 2.0) / uy.abs());
        let tip = [tx - offset * ux, ty - offset * uy];
        let back = [tip[0] - 5.0 * ux, tip[1] - 5.0 * uy];
        shape
            .line([x, y], tip, 1.25, LineCap::Round, p.muted)
            .stroke(
                [
                    [back[0] + 3.0 * uy, back[1] - 3.0 * ux],
                    tip,
                    [back[0] - 3.0 * uy, back[1] + 3.0 * ux],
                ],
                1.25,
                p.muted,
            )
    });
    let canvas = canvas(shape)
        .key("edges")
        .absolute(0.0, 0.0)
        .size(width, height)
        .inert()
        .a11y_hidden();
    diagram.push_child(
        el().key("diagram")
            .w_full()
            .h(height)
            .child(canvas)
            .children(visible.into_iter().map(control)),
    );
    diagram
}
