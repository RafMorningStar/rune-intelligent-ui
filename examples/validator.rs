// Compile the desktop CLI handler without linking the desktop renderer.
#[path = "../../opencode-rune/apps/desktop/src/session/timeline/genui/skill.rs"]
mod skill;

fn main() {
    if !skill::maybe_cli() {
        std::process::exit(2);
    }
}
