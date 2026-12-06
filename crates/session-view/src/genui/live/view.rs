use std::marker::PhantomData;

use rune::{El, TextEdit, Tx, col, el, row, text};
use rune_kit::{Slider, Switch, TextInput};
use rune_parts::live::{Action, Effect, Event, Expr, Frame, Limits, Node, State, TextRole, Value};

use super::Store;
use super::store::Binding;
use crate::{
    TimelineHost,
    palette::{self, Pal},
    style::{UI_MED, UI_SMALL},
};

struct View<'a, S> {
    store: Option<&'a Store>,
    palette: &'a Pal,
    binding: &'a Binding,
    enabled: bool,
    draft: bool,
    copied: &'a [String],
    host: PhantomData<S>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw<S: TimelineHost>(
    store: Option<&Store>,
    p: &Pal,
    binding: &Binding,
    state: &State,
    width: f32,
    enabled: bool,
    draft: bool,
    saved: Option<bool>,
    copied: &[String],
) -> El {
    let view = View::<S> {
        store,
        palette: p,
        binding,
        enabled,
        draft,
        copied,
        host: PhantomData,
    };
    let mut frame = binding.surface.frame(state);
    col()
        .key("interactive")
        .w_full()
        .gap(8.0)
        .px(14.0)
        .py(12.0)
        .radius(8.0)
        .fill(p.text.alpha(0.035))
        .children(view.node(
            &mut frame,
            binding.surface.root(),
            None,
            (width - 28.0).max(24.0),
        ))
        .children(saved.and_then(|saved| view.storage_controls(state, saved)))
        .children((enabled && store.is_some_and(|store| store.can_undo(binding))).then(|| {
            let binding = binding.clone();
            view.button("Undo last edit", false, true).key("undo-edit")
                .on_press_tx(move |s: &mut S, tx| {
                    if binding.current(s) && s.code_block_lang(rune_parts::live::LANG) && s.live_ui_mut().undo(&binding) {
                        tx.instant();
                    }
                })
        }))
}

impl<S: TimelineHost> View<'_, S> {
    fn storage_controls(&self, state: &State, saved: bool) -> Option<El> {
        self.binding.address.as_ref()?;
        if !saved && self.binding.surface.saved_settings(state).as_object()?.is_empty() {
            return None;
        }
        let binding = self.binding.clone();
        let forget = binding.clone();
        Some(row().key("host-settings").gap(6.0).flex_wrap()
            .child(self.button(if saved { "Update saved settings" } else { "Save settings" }, false, true)
                .key("save-settings")
                .help("Save numbers and switches on this device. Text fields are excluded.")
                .on_press_tx(move |s: &mut S, tx| {
                    if binding.current(s) && s.code_block_lang(rune_parts::live::LANG) && s.live_ui_can_save()
                        && let Some((store, address)) = s.live_ui().zip(binding.address.as_ref())
                    {
                        let settings = binding.surface.saved_settings(&store.state(&binding));
                        s.live_ui_save(&address.surface, &address.revision, Some(settings), tx);
                    }
                }))
            .children(saved.then(|| self.button("Forget saved settings", false, true)
                .key("forget-settings")
                .on_press_tx(move |s: &mut S, tx| {
                    if forget.current(s) && s.code_block_lang(rune_parts::live::LANG) && s.live_ui_can_save()
                        && let Some(address) = &forget.address
                    {
                        s.live_ui_save(&address.surface, &address.revision, None, tx);
                    }
                }))))
    }

    fn node(
        &self,
        frame: &mut Frame<'_>,
        node: &Node,
        index: Option<usize>,
        width: f32,
    ) -> Option<El> {
        if !frame.visible(node, index) {
            return None;
        }
        let p = self.palette;
        let kit = palette::kit(p);
        let (id, value) = match node {
            Node::Column { id, children, .. } | Node::Row { id, children, .. } => {
                let across = matches!(node, Node::Row { .. })
                    && width >= 480.0
                    && (2..=3).contains(&children.len());
                let child_width = if across {
                    (width - 12.0 * (children.len() - 1) as f32) / children.len() as f32
                } else {
                    width
                };
                let children = children
                    .iter()
                    .filter_map(|child| self.node(frame, child, index, child_width));
                let container = if across {
                    row()
                        .items_start()
                        .children(children.map(|child| child.w(child_width).min_w(0.0)))
                } else {
                    col().children(children)
                };
                (id, container.w_full().gap(12.0))
            }
            Node::Grid {
                id,
                columns,
                children,
                ..
            } => {
                let columns = (*columns)
                    .min(((width + 12.0) / 148.0).floor() as usize)
                    .max(1);
                let cell = (width - 12.0 * (columns - 1) as f32) / columns as f32;
                let children = children
                    .iter()
                    .filter_map(|child| self.node(frame, child, index, cell))
                    .map(|child| child.w(cell).min_w(0.0));
                (
                    id,
                    row()
                        .w_full()
                        .flex_wrap()
                        .items_start()
                        .gap(12.0)
                        .children(children),
                )
            }
            Node::Section {
                id,
                label,
                children,
                ..
            } => {
                let children = children
                    .iter()
                    .filter_map(|child| self.node(frame, child, index, width));
                (
                    id,
                    col()
                        .w_full()
                        .gap(8.0)
                        .child(
                            text(label)
                                .key("heading")
                                .role("heading")
                                .font(UI_MED)
                                .color(p.text)
                                .wrap(),
                        )
                        .child(
                            col()
                                .key("section-body")
                                .w_full()
                                .gap(8.0)
                                .children(children),
                        ),
                )
            }
            Node::Text {
                id, value, role, ..
            } => {
                let label = frame
                    .evaluate(value, index)
                    .map_or_else(|| "—".to_owned(), |v| v.display());
                let label = match role {
                    TextRole::Heading => text(label)
                        .role("heading")
                        .font(rune::TextStyle::new(16.0, 600.0).lh(23.0))
                        .color(p.text)
                        .wrap(),
                    TextRole::Caption => text(label).font(UI_SMALL).color(p.muted).wrap(),
                    TextRole::Metric => text(label)
                        .font(
                            rune::TextStyle::new(19.0, 560.0)
                                .lh(26.0)
                                .features("'tnum' 1"),
                        )
                        .color(p.text)
                        .wrap(),
                    TextRole::Math if label.len() <= 512 && !label.contains(['`', '\n', '\r']) => {
                        let src = format!("```math\n{label}\n```\n");
                        rune_kit::Markdown::new(&src)
                            .style(crate::style::markdown_style(p, p.text, width)
                                .math_scale(crate::scroller::device_scale()))
                            .scroll_wide(true)
                            .build(kit)
                    }
                    _ => text(label).font(crate::style::UI).color(p.text).wrap(),
                };
                (id, label)
            }
            Node::Divider { id, .. } => (id, el().w_full().h(1.0).fill(p.ring).a11y_hidden()),
            Node::Slider {
                id,
                label,
                state,
                min,
                max,
                step,
                ..
            } => {
                let value = frame.get(state).and_then(Value::number).unwrap_or(*min);
                let change = self.handler(id, index);
                let current = ((value * 1e9).round() / 1e9).to_string();
                let slider_width = width.min(320.0);
                let slider = Slider::new(format!("{id}-range"), value as f32)
                    .range((*min as f32)..=(*max as f32))
                    .step(*step as f32)
                    .label(label)
                    .hide_label()
                    .value_text(current.clone())
                    .width(slider_width)
                    .disabled(!self.enabled)
                    .on_change_tx(move |s: &mut S, value, done, tx| {
                        change(s, tx, Event::Slide(f64::from(value)), !done)
                    })
                    .build(kit);
                let caption = row()
                    .key("caption")
                    .w(slider_width)
                    .gap(8.0)
                    .justify_between()
                    .a11y_hidden()
                    .child(text(label).key("label").font(UI_SMALL).color(p.text).wrap())
                    .child(text(current).key("value").font(UI_SMALL).color(p.muted));
                (id, col().gap(3.0).child(caption).child(slider))
            }
            Node::Toggle {
                id, label, state, ..
            } => {
                let change = self.handler(id, index);
                let switch = Switch::new(frame.get(state) == Some(&Value::Bool(true)))
                    .label(label)
                    .disabled(!self.enabled)
                    .on_toggle_tx(move |s: &mut S, tx| change(s, tx, Event::Toggle, false))
                    .build(kit);
                (id, switch)
            }
            Node::Input {
                id, label, state, ..
            } => {
                let value = frame.get(state).map(Value::display).unwrap_or_default();
                (id, self.input(id, index, label, value))
            }
            Node::Choice {
                id,
                label,
                state,
                options,
                ..
            } => {
                let value = frame.get(state).map(Value::display).unwrap_or_default();
                let options = options.iter().enumerate().map(|(at, option)| {
                    let change = self.handler(id, index);
                    let selected = value == *option;
                    self.button(option, selected, self.enabled)
                        .key(format!("choice-{at}"))
                        .role("radio")
                        .checked(selected)
                        .on_press_tx(move |s: &mut S, tx| change(s, tx, Event::Choose(at), false))
                });
                (
                    id,
                    col()
                        .w_full()
                        .role("group")
                        .label(label)
                        .gap(4.0)
                        .child(text(label).key("label").font(UI_SMALL).color(p.text).wrap())
                        .child(
                            row()
                                .key("options")
                                .w_full()
                                .flex_wrap()
                                .gap(4.0)
                                .children(options),
                        ),
                )
            }
            Node::Button {
                id, label, action, ..
            } => {
                let enabled =
                    self.enabled && (!matches!(action, Action::FollowUp { .. }) || self.draft);
                let caption = match action {
                    Action::Copy { .. } => {
                        if self.copied.contains(&self.binding.key.copy_key(id, index)) {
                            format!("Copied {label}")
                        } else {
                            format!("Copy {label}")
                        }
                    }
                    Action::FollowUp { .. } => format!("Draft follow-up · {label}"),
                    _ => label.clone(),
                };
                let change = self.handler(id, index);
                (
                    id,
                    self.button(&caption, false, enabled)
                        .on_press_tx(move |s: &mut S, tx| change(s, tx, Event::Press, false)),
                )
            }
            Node::Bars {
                id,
                label,
                count,
                value,
                selected,
                highlight,
                ..
            } => {
                let count = frame.count(count, index);
                let selected = selected
                    .as_ref()
                    .and_then(|expr| frame.evaluate(expr, index))
                    .and_then(|value| value.number());
                (
                    id,
                    chart(
                        p,
                        frame,
                        label,
                        count,
                        value,
                        selected,
                        highlight.as_ref(),
                        width,
                    ),
                )
            }
            Node::Plot {
                id,
                label,
                x_label,
                y_label,
                count,
                series,
                selected,
                ..
            } => {
                let count = frame.count(count, index);
                let selected = selected
                    .as_ref()
                    .and_then(|expr| frame.evaluate(expr, index))
                    .and_then(|v| v.number())
                    .filter(|v| *v >= 0.0 && v.fract() == 0.0 && *v < count as f64)
                    .map(|v| v as usize);
                (
                    id,
                    super::plot::Plot {
                        label,
                        x_label,
                        y_label,
                        count,
                        series,
                        selected,
                        width,
                    }
                    .draw(p, frame),
                )
            }
            Node::Graph {
                id,
                label,
                state,
                nodes,
                edges,
                ..
            } => {
                let selected = state
                    .as_deref()
                    .and_then(|state| frame.get(state))
                    .map(Value::display);
                let view = super::graph::draw(
                    p,
                    frame,
                    label,
                    selected.as_deref(),
                    nodes,
                    edges,
                    index,
                    width,
                    |at, node, selected| {
                        if state.is_none() {
                            return row()
                                .px(8.0)
                                .py(4.0)
                                .min_h(32.0)
                                .radius(6.0)
                                .fill(p.bg_base)
                                .border(1.0, p.ring)
                                .child(text(&node.label).font(UI_SMALL).color(p.text).wrap());
                        }
                        let change = self.handler(id, index);
                        self.button(&node.label, selected, self.enabled)
                            .role("radio")
                            .checked(selected)
                            .on_press_tx(move |s: &mut S, tx| {
                                change(s, tx, Event::SelectVertex(at), false)
                            })
                    },
                );
                (id, view)
            }
            Node::Tree {
                id,
                label,
                value,
                target,
                steps,
                ..
            } => {
                let value = frame.evaluate(value, index);
                let target = target
                    .as_ref()
                    .and_then(|expr| frame.evaluate(expr, index))
                    .and_then(|v| v.number());
                let steps = steps
                    .as_ref()
                    .and_then(|expr| frame.evaluate(expr, index))
                    .and_then(|v| v.number());
                let diagram = match value {
                    Some(Value::Tree(tree)) => {
                        super::tree::draw(p, label, &tree, target, steps, width)
                    }
                    _ => super::status(p, "Tree data unavailable"),
                };
                (id, diagram)
            }
            Node::Repeat {
                id, count, child, ..
            } => {
                let count = frame.count(count, index);
                let rows = (0..count).filter_map(|at| {
                    self.node(frame, child, Some(at), width)
                        .map(|child| col().key(format!("repeat-{at}")).w_full().child(child))
                });
                (id, col().w_full().gap(6.0).children(rows))
            }
        };
        Some(value.key(id))
    }

    fn button(&self, label: &str, selected: bool, enabled: bool) -> El {
        let p = self.palette;
        let background = if selected {
            p.accent.alpha(0.18)
        } else {
            p.bg_base
        };
        row()
            .self_start()
            .min_w(0.0)
            .min_h(32.0)
            .px(10.0)
            .py(4.0)
            .center_y()
            .radius(6.0)
            .fill(background)
            .border(1.0, p.ring)
            .hover(p.hover)
            .press(p.layer2)
            .role("button")
            .label(label)
            .focusable(enabled)
            .disabled(!enabled)
            .focus_ring(1.0, 2.0, p.accent)
            .child(
                text(label)
                    .color(p.text)
                    .font(UI_SMALL)
                    .wrap()
                    .a11y_hidden(),
            )
    }

    fn input(&self, id: &str, index: Option<usize>, label: &str, value: String) -> El {
        let blank = TextEdit::new(&value);
        let edit = self
            .store
            .and_then(|store| store.editor(self.binding, id, index))
            .unwrap_or(&blank);
        let field = TextInput::new(edit).label(label).disabled(!self.enabled);
        let field = if self.enabled {
            let access = self.binding.clone();
            let on_edit = id.to_owned();
            let read = self.binding.clone();
            let on_change = id.to_owned();
            let change = self.handler(id, index);
            let focus = self.binding.clone();
            let selection = self.binding.clone();
            field
                .reveal_caret_on_focus(true)
                .on_edit(move |s: &mut S| {
                    if access.current(s) {
                        s.live_ui_mut().editor_mut(&access, &on_edit, index, &value)
                    } else {
                        s.live_ui_mut().detached_editor()
                    }
                })
                .on_focus_change(move |s: &mut S, _, tx| {
                    if !focus.current(s) {
                        return;
                    }
                    s.live_ui_mut().editor_changed(&focus);
                    tx.instant();
                })
                .on_input_selection(move |s: &mut S, tx| {
                    if !selection.current(s) {
                        return;
                    }
                    s.live_ui_mut().editor_changed(&selection);
                    tx.instant();
                })
                .on_change(move |s: &mut S, tx| {
                    if !read.current(s) {
                        return;
                    }
                    let field = s.live_ui_mut().editor_mut(&read, &on_change, index, "");
                    if field.text.len() > Limits::CHAT.text_bytes
                        || field.text.chars().any(|ch| ch.is_control() && ch != '\t')
                    {
                        let end = field.text.floor_char_boundary(Limits::CHAT.text_bytes);
                        let filtered: String = field.text[..end]
                            .chars()
                            .filter(|ch| !ch.is_control() || *ch == '\t')
                            .collect();
                        *field = TextEdit::new(&filtered);
                        tx.instant();
                    }
                    let text = field.text.clone();
                    change(s, tx, Event::Edit(text), false);
                })
        } else {
            field
        };
        col()
            .w_full()
            .gap(4.0)
            .child(
                text(label)
                    .key("label")
                    .font(UI_SMALL)
                    .color(self.palette.text)
                    .wrap(),
            )
            .child(field.build(palette::kit(self.palette)).key("field"))
    }

    fn handler(
        &self,
        id: &str,
        index: Option<usize>,
    ) -> impl Fn(&mut S, &mut Tx, Event, bool) + use<S> + 'static {
        let binding = self.binding.clone();
        let id = id.to_owned();
        let enabled = self.enabled;
        move |s, tx, event, dragging| {
            if !enabled || !binding.current(s) || !s.code_block_lang(rune_parts::live::LANG) {
                return;
            }
            let drag_at = dragging.then(|| tx.clock());
            match s
                .live_ui_mut()
                .dispatch(&binding, &id, index, event, drag_at)
            {
                Effect::Changed => tx.instant(),
                Effect::Copy(value) => {
                    tx.copy(value);
                    crate::copied::mark_copied(s, binding.key.copy_key(&id, index), tx);
                    tx.instant();
                }
                Effect::DraftFollowUp(value) => s.live_ui_draft(&value, tx),
                Effect::None => {}
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn chart(
    p: &Pal,
    frame: &mut Frame<'_>,
    label: &str,
    count: usize,
    value: &Expr,
    selected: Option<f64>,
    highlight: Option<&Expr>,
    width: f32,
) -> El {
    let values: Vec<_> = (0..count)
        .map(|index| {
            let value = frame
                .evaluate(value, Some(index))
                .and_then(|value| value.number());
            let active = selected == Some(index as f64)
                || highlight.is_some_and(|expr| {
                    frame.evaluate(expr, Some(index)) == Some(Value::Bool(true))
                });
            (value, active)
        })
        .collect();
    let max = values
        .iter()
        .filter_map(|(n, _)| n.map(f64::abs))
        .fold(0.0, f64::max);
    let negative = values.iter().any(|(n, _)| n.is_some_and(|n| n < 0.0));
    let ticks = (count.saturating_sub(1)).to_string();
    let bars = values.iter().enumerate().map(|(index, &(value, active))| {
        let caption = value.map_or_else(
            || format!("{index}: unavailable"),
            |v| {
                if active {
                    format!("{index}: {v:.8} (highlighted)")
                } else {
                    format!("{index}: {v:.8}")
                }
            },
        );
        let ratio = value
            .filter(|_| max > 0.0)
            .map_or(0.0, |v| (v.abs() / max) as f32);
        let size = if negative { 58.0 } else { 116.0 };
        let color = if active { p.accent } else { p.info.alpha(0.65) };
        let below = value.is_some_and(|v| v < 0.0);
        let bar = el()
            .w_full()
            .h(size * ratio)
            .radius(2.0)
            .fill(color)
            .a11y_hidden();
        let top = col().w_full().h(size).justify_end();
        let top = if below { top } else { top.child(bar.clone()) };
        let container = col()
            .key(format!("bar-{index}"))
            .role("img")
            .label(caption)
            .grow(1.0)
            .min_w(0.0)
            .child(top);
        let container = if negative {
            let bottom = col().w_full().h(size);
            container
                .child(el().w_full().h(1.0).fill(p.ring).a11y_hidden())
                .child(if below { bottom.child(bar) } else { bottom })
        } else {
            container
        };
        if count <= 8 {
            let caption = value.map_or_else(|| "—".to_owned(), chart_number);
            container.child(
                text(caption)
                    .key("value")
                    .font(UI_SMALL)
                    .color(p.muted)
                    .w_full()
                    .align(rune::Align::Center)
                    .a11y_hidden(),
            )
        } else {
            container
        }
    });
    let scale = if negative {
        format!("±{}", chart_number(max))
    } else {
        chart_number(max)
    };
    let title = row()
        .key("chart-heading")
        .w_full()
        .justify_between()
        .gap(8.0)
        .child(text(label).key("label").font(UI_SMALL).color(p.text).wrap())
        .child(
            text(&scale)
                .key("scale")
                .font(UI_SMALL)
                .color(p.muted)
                .label(format!("Chart scale {scale}")),
        );
    let mut view = col()
        .w_full()
        .gap(5.0)
        .role("group")
        .label(label)
        .child(title);
    if values.iter().all(|(value, _)| value.is_none()) {
        return view.child(text("Chart data unavailable").font(UI_SMALL).color(p.muted));
    }
    let gap = if width / (count.max(1) as f32) >= 5.0 {
        2.0
    } else {
        0.0
    };
    view.push_child(row().key("bars").w_full().gap(gap).children(bars));
    view.child(
        row()
            .key("axis")
            .w_full()
            .justify_between()
            .child(text("0").font(UI_SMALL).color(p.muted))
            .child(text(ticks).font(UI_SMALL).color(p.muted)),
    )
}

fn chart_number(value: f64) -> String {
    if value != 0.0 && !(0.001..1e6).contains(&value.abs()) {
        format!("{value:.3e}")
    } else {
        let rounded = format!("{value:.4}");
        rounded
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}
