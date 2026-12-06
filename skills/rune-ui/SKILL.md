---
name: rune-ui
description: "Create native interactive charts, forms, and simulations in Rune replies when local interaction helps the user understand or decide."
---

# Rune UI

Default to Markdown for facts, explanations, and short comparisons. Use math or a static diagram when it makes the explanation easier to read. Use a native interactive surface when the user benefits from manipulating inputs, exploring data, or walking through a process. Keep the takeaway in ordinary prose.

- Read [LIVE.md](LIVE.md) to compose and validate `ui-live` surfaces. This reference includes working and rejected examples.
- For structural schema, run `opencode-desktop --ui-skill schema` when that command is available. Validate a draft with `opencode-desktop --check-ui FILE`. The validator checks type and budget rules in addition to JSON shape.
- For a static `ui` outline, read [OUTLINES.md](OUTLINES.md).

Use one useful surface per answer when possible. Keep identifiers stable and instructions short. If the host supplies a surface and revision token for a requested change, use the version 2 replacement contract in LIVE.md and name each compatible state field to carry forward. Offer a textual result or correct an invalid surface when given a diagnostic. Local controls can update state, copy text, or prepare an editable follow-up. Privileged work goes through the normal user-approved agent flow.
