# `rune-parts`

Catalog, parser, validator, HTML exporter, and optional Rune element renderer (`features = ["view"]`) for ```` ```ui ```` generative UI outlines.

With default features, `rune-parts` is pure Rust with zero dependencies so CLIs, Workers, and Wasm builds can parse and check outlines without linking Rune. See [`../../skills/rune-ui/SKILL.md`](../../skills/rune-ui/SKILL.md) for the outline syntax and part catalog.

The optional `live` feature adds the versioned `ui-live` schema and bounded state evaluator. It uses Serde and works without the Rune GPU stack. `view` enables `live` for conversation renderers. See the [interactive skill reference](../../skills/rune-ui/LIVE.md).
