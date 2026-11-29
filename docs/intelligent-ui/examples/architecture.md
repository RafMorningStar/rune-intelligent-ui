Explore a subset of the workspace dependencies declared in `apps/desktop/Cargo.toml` and `crates/session-view/Cargo.toml`.

```ui-live
{
  "version": 1,
  "state": [
    {"id": "crate", "initial": ""},
    {"id": "expanded", "initial": false}
  ],
  "derived": [
    {
      "id": "details",
      "value": {
        "op": "if",
        "condition": {"op": "call", "function": "eq", "args": [{"op": "state", "name": "crate"}, {"op": "literal", "value": "desktop"}]},
        "then": {"op": "literal", "value": "apps/desktop/Cargo.toml wires the native window, composer, and plugin host."},
        "otherwise": {
          "op": "if",
          "condition": {"op": "call", "function": "eq", "args": [{"op": "state", "name": "crate"}, {"op": "literal", "value": "session"}]},
          "then": {"op": "literal", "value": "crates/session-view embeds the transcript, Markdown, timeline and interactive surfaces."},
          "otherwise": {
            "op": "if",
            "condition": {"op": "call", "function": "eq", "args": [{"op": "state", "name": "crate"}, {"op": "literal", "value": "kernel"}]},
            "then": {"op": "literal", "value": "crates/opencode-kernel provides window state slots and feature wiring."},
            "otherwise": {
              "op": "if",
              "condition": {"op": "call", "function": "eq", "args": [{"op": "state", "name": "crate"}, {"op": "literal", "value": "parts"}]},
              "then": {"op": "literal", "value": "crates/rune-parts parses outlines and validates interactive surfaces."},
              "otherwise": {
                "op": "if",
                "condition": {"op": "call", "function": "eq", "args": [{"op": "state", "name": "crate"}, {"op": "literal", "value": "runtime"}]},
                "then": {"op": "literal", "value": "crates/opencode-runtime provides headless runtime services."},
                "otherwise": {
                  "op": "if",
                  "condition": {"op": "call", "function": "eq", "args": [{"op": "state", "name": "crate"}, {"op": "literal", "value": "ui"}]},
                  "then": {"op": "literal", "value": "crates/opencode-ui provides shared controls, palettes and typography."},
                  "otherwise": {"op": "literal", "value": "Select a crate to inspect its role."}
                }
              }
            }
          }
        }
      }
    },
    {
      "id": "has-selection",
      "value": {"op": "call", "function": "not", "args": [{"op": "call", "function": "eq", "args": [{"op": "state", "name": "crate"}, {"op": "literal", "value": ""}]}]}
    }
  ],
  "root": {
    "component": "section",
    "id": "workspace",
    "label": "OpenCode Rune workspace",
    "children": [
      {"component": "toggle", "id": "expand", "label": "Show session-view dependencies", "state": "expanded"},
      {
        "component": "graph",
        "id": "dependencies",
        "label": "Crate dependencies",
        "state": "crate",
        "nodes": [
          {"id": "desktop", "label": "opencode-desktop", "column": 1, "row": 0},
          {"id": "session", "label": "session-view", "column": 0, "row": 1},
          {"id": "kernel", "label": "opencode-kernel", "column": 2, "row": 1},
          {"id": "parts", "label": "rune-parts", "column": 0, "row": 2, "when": {"op": "state", "name": "expanded"}},
          {"id": "runtime", "label": "opencode-runtime", "column": 1, "row": 2, "when": {"op": "state", "name": "expanded"}},
          {"id": "ui", "label": "opencode-ui", "column": 2, "row": 2, "when": {"op": "state", "name": "expanded"}}
        ],
        "edges": [
          {"from": "desktop", "to": "session"},
          {"from": "desktop", "to": "kernel"},
          {"from": "session", "to": "parts"},
          {"from": "session", "to": "runtime"},
          {"from": "session", "to": "ui"}
        ]
      },
      {"component": "text", "id": "details", "value": {"op": "state", "name": "details"}},
      {
        "component": "button",
        "id": "explain",
        "label": "selected crate",
        "when": {"op": "state", "name": "has-selection"},
        "action": {"action": "follow_up", "value": {"op": "state", "name": "details"}}
      }
    ]
  }
}
```

An arrow points from a crate to a dependency.
