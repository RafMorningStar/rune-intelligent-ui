Enter a number to insert or delete it. Step through a search for that number and follow the highlighted edges.

```ui-live
{
  "version": 1,
  "state": [
    {"id": "tree", "initial": {"tree": [8, 4, 12, 2, 6, 10, 14]}},
    {"id": "input", "initial": "6"},
    {"id": "step", "initial": 0}
  ],
  "derived": [
    {"id": "valid-number", "value": {"op": "call", "function": "is_number", "args": [{"op": "state", "name": "input"}]}},
    {"id": "value", "value": {"op": "call", "function": "parse_number", "args": [{"op": "state", "name": "input"}]}},
    {"id": "search-depth", "value": {"op": "call", "function": "tree_search_length", "args": [{"op": "state", "name": "tree"}, {"op": "state", "name": "value"}]}},
    {"id": "visited", "value": {"op": "call", "function": "min", "args": [{"op": "state", "name": "step"}, {"op": "state", "name": "search-depth"}]}}
  ],
  "root": {
    "component": "section",
    "id": "bst",
    "label": "Binary search tree",
    "children": [
      {"component": "input", "id": "value", "label": "Number", "state": "input"},
      {
        "component": "row",
        "id": "operations",
        "children": [
          {
            "component": "button",
            "id": "insert",
            "label": "Insert",
            "when": {"op": "state", "name": "valid-number"},
            "action": {"action": "set", "state": "tree", "value": {"op": "call", "function": "tree_insert", "args": [{"op": "state", "name": "tree"}, {"op": "state", "name": "value"}]}}
          },
          {
            "component": "button",
            "id": "delete",
            "label": "Delete",
            "when": {"op": "state", "name": "valid-number"},
            "action": {"action": "set", "state": "tree", "value": {"op": "call", "function": "tree_remove", "args": [{"op": "state", "name": "tree"}, {"op": "state", "name": "value"}]}}
          },
          {"component": "button", "id": "reset", "label": "Reset", "action": {"action": "reset"}}
        ]
      },
      {
        "component": "tree",
        "id": "diagram",
        "label": "Nodes and search path",
        "value": {"op": "state", "name": "tree"},
        "target": {"op": "state", "name": "value"},
        "steps": {"op": "state", "name": "visited"}
      },
      {
        "component": "row",
        "id": "search",
        "children": [
          {
            "component": "button",
            "id": "previous",
            "label": "Previous node",
            "when": {
              "op": "if",
              "condition": {"op": "state", "name": "valid-number"},
              "then": {"op": "call", "function": "less", "args": [{"op": "literal", "value": 0}, {"op": "state", "name": "visited"}]},
              "otherwise": {"op": "literal", "value": false}
            },
            "action": {"action": "set", "state": "step", "value": {"op": "call", "function": "sub", "args": [{"op": "state", "name": "visited"}, {"op": "literal", "value": 1}]}}
          },
          {
            "component": "button",
            "id": "next",
            "label": "Visit next node",
            "when": {
              "op": "if",
              "condition": {"op": "state", "name": "valid-number"},
              "then": {"op": "call", "function": "less", "args": [{"op": "state", "name": "visited"}, {"op": "state", "name": "search-depth"}]},
              "otherwise": {"op": "literal", "value": false}
            },
            "action": {"action": "set", "state": "step", "value": {"op": "call", "function": "add", "args": [{"op": "state", "name": "visited"}, {"op": "literal", "value": 1}]}}
          }
        ]
      }
    ]
  }
}
```

Smaller values go left and larger values go right. This tree supports up to five levels.
