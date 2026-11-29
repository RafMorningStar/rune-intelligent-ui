use crate::note::{fence_close, fence_open};

/// Rechecks the exact closed fence that conferred authority on a native control.
pub fn fence_matches(markdown: &str, mut line_number: usize, source: &str) -> bool {
    if !source.ends_with('\n') {
        return false;
    }
    let mut rest = markdown;
    let mut fence = None;
    while line_number != 0 && !rest.is_empty() {
        let end = rest.find('\n').map_or(rest.len(), |at| at + 1);
        let (line, after) = rest.split_at(end);
        rest = after;
        let text = line.trim_end_matches(['\r', '\n']);
        line_number -= 1;
        match fence {
            Some((marker, width)) if fence_close(text, marker, width) => fence = None,
            Some(_) => {}
            None => {
                if let Some((marker, width, language)) = fence_open(text) {
                    if line_number == 0 {
                        return language.split_whitespace().next() == Some(super::LANG)
                            && rest
                                .strip_prefix(source)
                                .and_then(|suffix| suffix.lines().next())
                                .is_some_and(|close| fence_close(close, marker, width));
                    }
                    fence = Some((marker, width));
                }
            }
        }
    }
    false
}
