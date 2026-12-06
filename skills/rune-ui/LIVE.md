# Interactive Rune surfaces, version 1

Fence an interactive surface with `ui-live`. Use ordinary Markdown around it. The surface is one JSON object with `version: 1`, optional `state` and `derived` arrays, and one `root` component. Keep the rest of the explanation readable if the surface cannot render. Use `ui` for a static layout sketch and plain text for a direct answer.

State entries have `id` and `initial`. Initial values are numbers, booleans, strings, or ordered numeric trees. Derived entries have `id` and `value`, an expression. Declare dependencies before their consumers. Computations are local. IDs start with an ASCII letter, use letters, digits, `_` or `-`, and are unique within the state or component namespace. Give every control a visible label that explains the input. The host assigns visual styles and switches rows to columns in narrow space.

## Components

| `component` | Fields in addition to `id` and optional boolean `when` |
| --- | --- |
| `column`, `row` | `children`, an array of components |
| `section` | `label`, `children` |
| `text` | `value`, an expression displayed as plain text |
| `divider` | None |
| `slider` | `label`, `state`, `min`, `max`, `step`. Endpoints and the initial value must fall on the step grid. |
| `toggle` | `label`, boolean `state` |
| `input` | `label`, unique string `state`. Put text inputs outside repeats. |
| `choice` | `label`, string `state`, `options` with 1–8 unique strings including the initial value |
| `button` | `label`, `action` |
| `bars` | `label`, numeric `count`, numeric `value` for each zero-based `index`, optional numeric `selected` index or boolean `highlight` evaluated per bar |
| `graph` | `label`, optional writable string `state` for the selected node ID, `nodes`, `edges` |
| `tree` | `label`, a `value` expression containing an ordered numeric tree, optional numeric `target` and `steps` for search highlighting |
| `repeat` | Numeric `count`, one `child`. Its descendants may access `index`. Use a single level of repetition. |

`when`, `count`, `value` and `selected` take expressions where applicable. Counts are truncated and clamped to 0–64. A bar's label should identify the measured value. Also show the selected value in text for users who cannot distinguish the chart colors.

Each graph node has `id`, a short `label`, a `column` from 0–3, a `row` from 0–7, and optional boolean `when`. Use distinct cells. Edges have `from` and `to` node IDs. Only visible endpoints are connected. A graph supports up to 24 nodes and 40 edges. Initialize graph selection to `""` or one of its node IDs. Omit `state` for a static diagram. Use short node labels and put descriptions in a text node visible after selection.

An ordered numeric tree is a JSON object such as `{"tree":[8,4,12,2,6,10,14]}`. Use heap order with the root at index 0 and children at `2i + 1` and `2i + 2`. Put `null` in empty positions. Each value must be unique and satisfy the ordering of a binary search tree. A tree fits in up to five levels. The tree component highlights the first `steps` nodes visited while searching for `target`. Omit `steps` to highlight the whole path.

## Expressions

| Form | Fields |
| --- | --- |
| `{"op":"literal","value":4}` | Any supported value |
| `{"op":"state","name":"quantity"}` | An initialized or earlier derived value |
| `{"op":"lookup","index":…, "items":[…, …]}` | A numeric index and a bounded list of same-type expressions |
| `{"op":"index"}` | The zero-based index in a repeat child or a chart's `value` |
| `{"op":"if","condition":…, "then":…, "otherwise":…}` | A boolean and same-type branches |
| `{"op":"call","function":"add","args":[…, …]}` | Use the functions below |

- Numbers take `add`, `sub`, `mul`, `div`, `pow`, `min`, `max`, and `less` with two arguments. `exp`, `floor`, and `factorial` take one. `factorial` accepts integers 0–170.
- `eq` takes two values of the same type. `and` and `or` take two booleans, and `not` takes one.
- `concat` joins two strings and `length` counts characters. `ascii_identifier` accepts a string starting with an ASCII letter and containing only ASCII letters, digits, `_` or `-`. `fixed` and `scientific` format a number with an integer precision of 0–9 and return strings.
- `parse_number` reads finite decimal text. `is_number` tests whether text can be parsed. `tree_insert` and `tree_remove` take a tree and a number and return a new tree. `tree_search_length` takes the same arguments and returns the number of visited nodes. An insert keeps the existing tree when the value already exists or would exceed five levels.
- Invalid arithmetic has no value. Use `if` to guard division by zero and other undefined results. Derived values cannot refer forward or form cycles.

## Actions

| Action object | Result of activating its button |
| --- | --- |
| `{"action":"set","state":"quantity","value":…}` | Updates a writable state field with a compatible value |
| `{"action":"reset"}` | Restores all initial values for this surface |
| `{"action":"copy","value":…}` | Copies the evaluated string to the user's clipboard |
| `{"action":"follow_up","value":…}` | Places the evaluated string as quoted context in an empty agent composer. The user can edit it and choose Send. |

The runtime accepts only the components, properties and actions above. Use ordinary OpenCode approval for filesystem or tool work. A surface cannot invoke tools, access credentials or data from other surfaces, open links, run scripts, or change repository files. Use at most 48 KiB, 96 components, 10 component levels, 32 state and derived values, and 1 KiB per string. The host also limits expanded nodes and evaluation work. Keep typical output far smaller.

## Example

```ui-live
{
  "version": 1,
  "state": [{"id":"quantity","initial":2}],
  "derived": [{"id":"total","value":{"op":"call","function":"mul","args":[{"op":"state","name":"quantity"},{"op":"literal","value":8}]}}],
  "root": {"component":"section","id":"cost","label":"Cost in dollars","children":[
    {"component":"slider","id":"quantity","label":"Quantity","state":"quantity","min":1,"max":12,"step":1},
    {"component":"text","id":"total","value":{"op":"state","name":"total"}},
    {"component":"button","id":"reset","label":"Reset","action":{"action":"reset"}}
  ]}
}
```

A button with `{"action":"shell"}` is invalid. A `set` targeting `total` is invalid because derived values are read-only. To explain the difference between `git commit` and `git push`, answer in Markdown and omit the surface. If validation fails, fix the first diagnostic and check again with `opencode-desktop --check-ui FILE`; offer a textual answer if the UI remains unavailable.

## Plots, grids, and numeric collections

Rune v1 implementations that advertise these additions also accept `grid`, `plot`, text roles, and bounded numeric collections. Continue using the same version number and consult the running client's JSON Schema when in doubt.

| Addition | Fields and behavior |
| --- | --- |
| `grid` | `columns` from 1–4 and `children`. It shows fewer columns in narrow panes. |
| `text.role` | `body` (default), `heading`, `caption`, `metric`, or `math`. Math accepts a single line of TeX up to 512 bytes. |
| `plot` | `label`, `x_label`, `y_label`, numeric `count`, and `series`. Each series has a `label`, `mark` (`bar` or `line`), and numeric `value` evaluated with `index`. Supply one to three series and an optional numeric `selected` index. |
| `graph.edges[].when` | Optional Boolean expression. An edge also needs two visible endpoints. |

A numeric list is a homogeneous JSON array, such as `[2,4,8]`. Store it directly in state or derive it with `{"op":"range","count":…, "value":…}`. The numeric `value` runs once per bounded index. Counts are truncated and clamped to 0–64. `{"op":"filter","values":…, "when":…}` preserves the order of a numeric list and keeps items where the boolean predicate is true. Within either operation, `{"op":"range_index"}` reads the innermost index and `{"op":"range_index","outer":1}` reads the surrounding index. A chart or repeat `index` keeps its own value.

`at(list, index)` reads one item. `set_at(list, index, number)` returns an updated list. `count(list)` and `sum(list)` return numbers. Out-of-range access is undefined and renders as unavailable. `sqrt`, `ceil`, and Euclidean `mod` are available for numbers.

Prefer form controls with clear units. Use a shared axis and short series labels for comparisons. Use markup outside the fence for supporting prose. UI text and plot hover labels are plain text.

## Version 2 and conversation revisions

Use version 2 for a complete surface the user may ask to extend. It has the same component and
expression grammar as version 1. For the first surface, emit version 2 without a `replace` field.
Rune assigns the surface and revision tokens after it accepts the reply. Clients that only know
version 1 can still read the surrounding Markdown.

When a user asks to change a surface and Rune supplies a matching reference in
`<rune-revisions>`, send a complete version 2 document with a `replace` object. Use the exact
tokens. A replacement schema fragment looks like this.

```json
{
  "surface": "00000000000000000000000000000001",
  "revision": "00000000000000000000000000000002",
  "migrate": [{"from": "rate", "to": "rate"}]
}
```

These tokens are examples. The replacement requires a full `root` and any `state` and `derived`
definitions it uses. Each migration specifies an old writable field and a unique new writable
field of the same type. Fields omitted from migration use the new declared defaults. If a
mapped value falls outside the new domain, the new default applies. A stale token, missing
migration source, incompatible type, malformed document, or interrupted reply leaves the current
surface usable. Ask which surface to update if the user request and supplied references are
ambiguous. Explain the result in prose when references are unavailable.

Version 2 commits after the assistant's step completes and the host validates the entire fence.
During interaction, Rune may provide its own Undo and Save settings controls. Those controls
belong to the host. The model-facing action vocabulary remains `set`, `reset`, `copy`, and
`follow_up`. A user can explicitly save numbers and switches on this device. Text and collections
stay out of the saved snapshot. The host shares only tokens and writable field names with the
model.
