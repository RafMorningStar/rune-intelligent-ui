//! Generates the `rune-ui` agent skill from [`rune_parts::CATALOG`] and handles `--ui-skill` /
//! `--check-ui` before the window or GPU starts, so the skill text can never drift from the parser.

use std::fmt::Write as _;
use std::process::exit;

use rune_parts::{Block, BudgetProfile, CATALOG, Issue, Kids, check, check_outline, docs, live, parse_note};

/// Renders the complete `skills/rune-ui/SKILL.md` document directly from [`rune_parts::CATALOG`].
pub fn render() -> String {
    let budget = BudgetProfile::CHAT;
    let mut out = String::with_capacity(4096);

    writeln!(out, "---").ok();
    writeln!(out, "name: rune-ui").ok();
    writeln!(
        out,
        "description: \"Compose native outlines and interactive surfaces in OpenCode (Rune) replies. Use for UI mockups, comparisons, charts, simulations, or forms where a visual or interactive response helps.\""
    )
    .ok();
    writeln!(out, "---\n\n# Generative UI outlines (`ui`)\n").ok();
    writeln!(
        out,
        "In OpenCode (Rune), a ```` ```ui ```` code fence in a chat reply renders as native UI parts instead of a raw code block. Surround it with ordinary Markdown prose, headings, or code fences as needed.\n"
    )
    .ok();
    writeln!(out, "Use ordinary Markdown for direct explanations. For working controls, computed values, or charts, read [the interactive surface reference](LIVE.md) and use a `ui-live` fence. The local runtime needs no additional model turns for slider, toggle, and form interactions.\n").ok();
    writeln!(out, "## Rules\n").ok();
    writeln!(out, "- Every non-blank line begins with a part name from the catalog below.").ok();
    writeln!(out, "- Indent child lines by **2 spaces** per level (spaces only, never tabs; the first line is unindented).").ok();
    writeln!(
        out,
        "- Keep outlines compact: at most **{}** lines per outline, **{}** nested container frames, and **{}** words on one line.",
        budget.nodes, budget.depth, budget.leaf_words
    )
    .ok();
    writeln!(
        out,
        "- Never invent part names, pixel sizes, or hex colors. Color comes only from `{{tone}}` words:"
    )
    .ok();
    writeln!(out, "  - **Done (green):** `{{done}}`, `{{ship}}`, `{{merged}}`, `{{after}}`, `{{works}}`, `{{pass}}`, `{{fixed}}`, `{{live}}`, `{{landed}}`, `{{built}}`, `{{ok}}`, `{{yes}}`, `{{on}}`").ok();
    writeln!(out, "  - **Risk (red):** `{{risk}}`, `{{blocked}}`, `{{broken}}`, `{{bug}}`, `{{fail}}`, `{{error}}`, `{{warning}}`, `{{danger}}`, `{{revert}}`, `{{no}}`").ok();
    writeln!(out, "  - **Proposal (amber):** `{{proposal}}`, `{{hold}}`, `{{draft}}`, `{{plan}}`, `{{next}}`, `{{pending}}`, `{{waiting}}`, `{{todo}}`, `{{review}}`, `{{decide}}`").ok();
    writeln!(out, "  - **Working:** `{{working}}`, `{{running}}`, `{{building}}`").ok();
    writeln!(out, "  - **Accent:** `{{accent}}`, `{{primary}}`, `{{pick}}`, `{{recommended}}`\n").ok();
    writeln!(out, "## Parts catalog\n\n| Syntax | Children | Draws |\n| --- | --- | --- |").ok();
    for s in CATALOG {
        let kids = match s.kids {
            Kids::Any => "any part".to_owned(),
            Kids::None => "none".to_owned(),
            Kids::Only(allowed) => {
                let list = allowed.iter().map(|k| format!("`{k}`")).collect::<Vec<_>>().join(", ");
                format!("only {list}")
            }
        };
        let syntax = s.syntax.replace('|', "\\|");
        writeln!(out, "| `{syntax}` | {kids} | {} |", s.about).ok();
    }

    writeln!(out, "\n## Examples by part").ok();
    for s in CATALOG {
        writeln!(out, "\n### `{}` — {}\n\n```ui\n{}\n```", s.syntax, s.about, s.example).ok();
    }

    writeln!(out, "\n## Checking an outline\n").ok();
    writeln!(
        out,
        "Validate a reply or standalone outline from the command line (`0` when clean, `1` with line numbers and suggestions when invalid):\n"
    )
    .ok();
    writeln!(out, "~~~~sh\nopencode-desktop --check-ui - <<'EOF'\n```ui").ok();
    if let Some(first) = CATALOG.first() {
        writeln!(out, "{}", first.example).ok();
    }
    writeln!(out, "```\nEOF\n~~~~").ok();
    out
}

/// Checks either a full Markdown reply containing ```` ```ui ```` fences or a bare outline against
/// [`BudgetProfile::CHAT`].
pub fn check_input(input: &str) -> Vec<Issue> {
    let validate = |body: &str, line| live::Surface::parse(body, live::Limits::CHAT).err().map(|err| Issue {
        line: line + err.line,
        msg: err.message,
    });
    let blocks = parse_note(input, false);
    let mut issues = Vec::new();
    let mut fenced = false;
    for block in blocks {
        match block {
            Block::Ui { .. } => fenced = true,
            Block::Fence { line, lang, body, open } if lang == live::LANG => {
                fenced = true;
                if open {
                    issues.push(Issue { line, msg: "the ui-live fence is never closed".into() });
                } else if let Some(issue) = validate(&body, line) {
                    issues.push(issue);
                }
            }
            _ => {}
        }
    }
    if fenced {
        issues.extend(check(input, &BudgetProfile::CHAT));
        issues.sort_by_key(|issue| issue.line);
    } else if input.trim_start().starts_with('{') {
        issues.extend(validate(input, 0));
    } else {
        issues.extend(check_outline(input, &BudgetProfile::CHAT));
    }
    issues
}

/// Handles `--ui-skill [PART]` and `--check-ui FILE|-` before window/GPU startup.
pub fn maybe_cli() -> bool {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(pos) = args.iter().position(|a| a == "--ui-skill") {
        let part = args.get(pos + 1).filter(|s| !s.starts_with('-')).map(String::as_str);
        match part {
            None => print!("{}", include_str!("../../../../../../skills/rune-ui/SKILL.md")),
            Some("hint") => print!("{}", live::GENERATION_HINT),
            Some("schema") => println!("{}", live::json_schema().to_value()),
            Some("outlines") => print!("{}", render()),
            Some("live") => print!("{}", include_str!("../../../../../../skills/rune-ui/LIVE.md")),
            Some(name) => match docs(Some(name)) {
                Ok(text) => print!("{text}"),
                Err(err) => {
                    eprintln!("opencode-desktop: {err}");
                    exit(1);
                }
            },
        }
        return true;
    }
    if args.iter().any(|a| a == "--inspect-ui") {
        let Ok(src) = std::io::read_to_string(std::io::stdin()) else { exit(2) };
        let mut surfaces = Vec::new();
        let mut legacy_fences = 0;
        for block in parse_note(&src, false) {
            if matches!(block, Block::Ui { .. }) { legacy_fences += 1; }
            if let Block::Fence { line, lang, body, open } = block && lang == live::LANG {
                let diagnostic = if open {
                    serde_json::json!({"error": "unclosed ui-live fence", "stage": "structure", "error_line": line})
                } else {
                    match live::Surface::parse(&body, live::Limits::CHAT) {
                        Ok(plan) => serde_json::json!({"error": null, "stage": null, "error_line": null,
                            "version": if plan.revisable() { live::REVISABLE_VERSION } else { live::VERSION },
                            "writable": plan.state_fields().take(8).collect::<Vec<_>>(),
                            "replace": plan.replacement().map(|r| serde_json::json!({"surface": r.surface, "revision": r.revision}))}),
                        Err(error) => serde_json::json!({"error": error.message, "stage": error.stage.as_str(), "error_line": line + error.line}),
                    }
                };
                let mut diagnostic = diagnostic;
                diagnostic["line"] = serde_json::json!(line);
                diagnostic["bytes"] = serde_json::json!(body.len());
                surfaces.push(diagnostic);
            }
        }
        println!("{}", serde_json::json!({ "surfaces": surfaces, "legacy_fences": legacy_fences }));
        return true;
    }
    if let Some(pos) = args.iter().position(|a| a == "--check-ui") {
        let Some(path) = args.get(pos + 1) else {
            eprintln!("usage: opencode-desktop --check-ui <FILE|->");
            exit(2);
        };
        let src = if path == "-" {
            std::io::read_to_string(std::io::stdin())
        } else {
            std::fs::read_to_string(path)
        };
        let src = match src {
            Ok(s) => s,
            Err(err) => {
                eprintln!("opencode-desktop: {path}: {err}");
                exit(1);
            }
        };
        let issues = check_input(&src);
        for issue in &issues {
            println!("{issue}");
        }
        if !issues.is_empty() {
            exit(1);
        }
        return true;
    }
    false
}
