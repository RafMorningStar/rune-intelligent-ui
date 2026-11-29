Use λ to set the expected number of events in an interval. Select an event count to see its probability.

```ui-live
{
  "version": 1,
  "state": [
    {"id": "lambda", "initial": 4},
    {"id": "x", "initial": 3}
  ],
  "derived": [
    {
      "id": "probability",
      "value": {
        "op": "call",
        "function": "div",
        "args": [{"op": "call", "function": "mul", "args": [{"op": "call", "function": "exp", "args": [{"op": "call", "function": "sub", "args": [{"op": "literal", "value": 0}, {"op": "state", "name": "lambda"}]}]}, {"op": "call", "function": "pow", "args": [{"op": "state", "name": "lambda"}, {"op": "state", "name": "x"}]}]}, {"op": "call", "function": "factorial", "args": [{"op": "state", "name": "x"}]}]
      }
    }
  ],
  "root": {
    "component": "section",
    "id": "poisson",
    "label": "Poisson distribution",
    "children": [
      {
        "component": "row",
        "id": "parameters",
        "children": [
          {"component": "slider", "id": "rate", "label": "Expected events (λ)", "state": "lambda", "min": 0, "max": 20, "step": 0.25},
          {"component": "slider", "id": "events", "label": "Event count (x)", "state": "x", "min": 0, "max": 40, "step": 1}
        ]
      },
      {
        "component": "text",
        "id": "probability",
        "value": {
          "op": "call",
          "function": "concat",
          "args": [{"op": "literal", "value": "P(X = x) = "}, {"op": "if", "condition": {"op": "call", "function": "less", "args": [{"op": "state", "name": "probability"}, {"op": "literal", "value": 1e-05}]}, "then": {"op": "call", "function": "scientific", "args": [{"op": "state", "name": "probability"}, {"op": "literal", "value": 7}]}, "otherwise": {"op": "call", "function": "fixed", "args": [{"op": "state", "name": "probability"}, {"op": "literal", "value": 7}]}}]
        }
      },
      {
        "component": "bars",
        "id": "distribution",
        "label": "Probability by event count",
        "count": {"op": "literal", "value": 41},
        "selected": {"op": "state", "name": "x"},
        "value": {
          "op": "call",
          "function": "div",
          "args": [{"op": "call", "function": "mul", "args": [{"op": "call", "function": "exp", "args": [{"op": "call", "function": "sub", "args": [{"op": "literal", "value": 0}, {"op": "state", "name": "lambda"}]}]}, {"op": "call", "function": "pow", "args": [{"op": "state", "name": "lambda"}, {"op": "index"}]}]}, {"op": "call", "function": "factorial", "args": [{"op": "index"}]}]
        }
      },
      {"component": "button", "id": "reset", "label": "Reset", "action": {"action": "reset"}}
    ]
  }
}
```

The bars show the probability mass at counts 0–40. Outcomes beyond 40 remain possible when λ is positive.
