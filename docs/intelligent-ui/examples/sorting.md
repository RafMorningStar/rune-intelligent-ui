Step through bubble sort on `[4, 2, 3, 1]`. The highlighted bars mark the next comparison.

```ui-live
{
  "version": 1,
  "state": [
    {"id": "step", "initial": 0}
  ],
  "derived": [],
  "root": {
    "component": "section",
    "id": "sort",
    "label": "Bubble sort",
    "children": [
      {
        "component": "text",
        "id": "current",
        "value": {
          "op": "lookup",
          "index": {"op": "state", "name": "step"},
          "items": [
            {"op": "literal", "value": "Compare the first two values: 4 and 2."},
            {"op": "literal", "value": "Swap 4 and 2. Compare 4 and 3."},
            {"op": "literal", "value": "Swap 4 and 3. Compare 4 and 1."},
            {"op": "literal", "value": "Swap 4 and 1. Compare 2 and 3."},
            {"op": "literal", "value": "Keep 2 and 3 in place. Compare 3 and 1."},
            {"op": "literal", "value": "Swap 3 and 1. Compare 2 and 1."},
            {"op": "literal", "value": "Swap 2 and 1. The array is sorted."}
          ]
        }
      },
      {
        "component": "bars",
        "id": "array",
        "label": "Array values by position",
        "count": {"op": "literal", "value": 4},
        "value": {
          "op": "lookup",
          "index": {"op": "state", "name": "step"},
          "items": [
            {
              "op": "lookup",
              "index": {"op": "index"},
              "items": [{"op": "literal", "value": 4}, {"op": "literal", "value": 2}, {"op": "literal", "value": 3}, {"op": "literal", "value": 1}]
            },
            {
              "op": "lookup",
              "index": {"op": "index"},
              "items": [{"op": "literal", "value": 2}, {"op": "literal", "value": 4}, {"op": "literal", "value": 3}, {"op": "literal", "value": 1}]
            },
            {
              "op": "lookup",
              "index": {"op": "index"},
              "items": [{"op": "literal", "value": 2}, {"op": "literal", "value": 3}, {"op": "literal", "value": 4}, {"op": "literal", "value": 1}]
            },
            {
              "op": "lookup",
              "index": {"op": "index"},
              "items": [{"op": "literal", "value": 2}, {"op": "literal", "value": 3}, {"op": "literal", "value": 1}, {"op": "literal", "value": 4}]
            },
            {
              "op": "lookup",
              "index": {"op": "index"},
              "items": [{"op": "literal", "value": 2}, {"op": "literal", "value": 3}, {"op": "literal", "value": 1}, {"op": "literal", "value": 4}]
            },
            {
              "op": "lookup",
              "index": {"op": "index"},
              "items": [{"op": "literal", "value": 2}, {"op": "literal", "value": 1}, {"op": "literal", "value": 3}, {"op": "literal", "value": 4}]
            },
            {
              "op": "lookup",
              "index": {"op": "index"},
              "items": [{"op": "literal", "value": 1}, {"op": "literal", "value": 2}, {"op": "literal", "value": 3}, {"op": "literal", "value": 4}]
            }
          ]
        },
        "highlight": {
          "op": "call",
          "function": "or",
          "args": [{"op": "call", "function": "eq", "args": [{"op": "index"}, {"op": "lookup", "index": {"op": "state", "name": "step"}, "items": [{"op": "literal", "value": 0}, {"op": "literal", "value": 1}, {"op": "literal", "value": 2}, {"op": "literal", "value": 0}, {"op": "literal", "value": 1}, {"op": "literal", "value": 0}, {"op": "literal", "value": -2}]}]}, {"op": "call", "function": "eq", "args": [{"op": "index"}, {"op": "call", "function": "add", "args": [{"op": "lookup", "index": {"op": "state", "name": "step"}, "items": [{"op": "literal", "value": 0}, {"op": "literal", "value": 1}, {"op": "literal", "value": 2}, {"op": "literal", "value": 0}, {"op": "literal", "value": 1}, {"op": "literal", "value": 0}, {"op": "literal", "value": -2}]}, {"op": "literal", "value": 1}]}]}]
        }
      },
      {
        "component": "row",
        "id": "buttons",
        "children": [
          {
            "component": "button",
            "id": "previous",
            "when": {"op": "call", "function": "less", "args": [{"op": "literal", "value": 0}, {"op": "state", "name": "step"}]},
            "label": "Previous",
            "action": {"action": "set", "state": "step", "value": {"op": "call", "function": "sub", "args": [{"op": "state", "name": "step"}, {"op": "literal", "value": 1}]}}
          },
          {
            "component": "button",
            "id": "forward",
            "when": {"op": "call", "function": "less", "args": [{"op": "state", "name": "step"}, {"op": "literal", "value": 6}]},
            "label": "Next",
            "action": {"action": "set", "state": "step", "value": {"op": "call", "function": "add", "args": [{"op": "state", "name": "step"}, {"op": "literal", "value": 1}]}}
          },
          {"component": "button", "id": "reset", "label": "Reset", "action": {"action": "reset"}}
        ]
      }
    ]
  }
}
```

Each pass moves its largest unsorted value to the right.
