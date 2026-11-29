Choose an environment and enter a service name to build a configuration snippet.

```ui-live
{
  "version": 1,
  "state": [
    {"id": "environment", "initial": "development"},
    {"id": "name", "initial": ""},
    {"id": "debug", "initial": false}
  ],
  "derived": [
    {
      "id": "has-name",
      "value": {
        "op": "call",
        "function": "and",
        "args": [{"op": "call", "function": "ascii_identifier", "args": [{"op": "state", "name": "name"}]}, {"op": "call", "function": "less", "args": [{"op": "call", "function": "length", "args": [{"op": "state", "name": "name"}]}, {"op": "literal", "value": 25}]}]
      }
    },
    {
      "id": "preview",
      "value": {
        "op": "call",
        "function": "concat",
        "args": [{"op": "call", "function": "concat", "args": [{"op": "call", "function": "concat", "args": [{"op": "call", "function": "concat", "args": [{"op": "literal", "value": "SERVICE_NAME="}, {"op": "state", "name": "name"}]}, {"op": "literal", "value": "\nENVIRONMENT="}]}, {"op": "state", "name": "environment"}]}, {"op": "if", "condition": {"op": "state", "name": "debug"}, "then": {"op": "literal", "value": "\nDEBUG=1"}, "otherwise": {"op": "literal", "value": "\nDEBUG=0"}}]
      }
    }
  ],
  "root": {
    "component": "section",
    "id": "configure",
    "label": "Service configuration",
    "children": [
      {"component": "choice", "id": "environment", "label": "Environment", "state": "environment", "options": ["development", "staging", "production"]},
      {"component": "input", "id": "name", "label": "Service name", "state": "name"},
      {"component": "toggle", "id": "debug", "label": "Debug logging", "state": "debug"},
      {"component": "text", "id": "preview", "when": {"op": "state", "name": "has-name"}, "value": {"op": "state", "name": "preview"}},
      {
        "component": "text",
        "id": "required",
        "when": {"op": "call", "function": "not", "args": [{"op": "state", "name": "has-name"}]},
        "value": {"op": "literal", "value": "Enter a service name of 1–24 letters, digits, dashes, or underscores, starting with a letter."}
      },
      {
        "component": "button",
        "id": "copy",
        "when": {"op": "state", "name": "has-name"},
        "label": "configuration",
        "action": {"action": "copy", "value": {"op": "state", "name": "preview"}}
      }
    ]
  }
}
```

Copy the preview when it matches your setup.
