#[derive(Clone, Copy)]
struct Glyph { ch: char, synthetic: bool }

fn selection(lines: &[(&[Glyph], bool)]) -> Option<String> {
    let mut result = String::new();
    let mut seen = false;
    for (glyphs, same_baseline) in lines {
        let end = glyphs.iter().rposition(|g| !g.synthetic || !g.ch.is_whitespace()).map_or(0, |i| i + 1);
        let current: String = glyphs[..end].iter().map(|g| g.ch).collect();
        if current.is_empty() { continue; }
        if seen {
            if !same_baseline { result.push('\n'); }
            else if !result.ends_with(char::is_whitespace) && !current.starts_with(char::is_whitespace) { result.push(' '); }
        }
        result.push_str(&current);
        seen = true;
    }
    seen.then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn glyph(ch: char) -> Glyph { Glyph { ch, synthetic: false } }
    fn gap() -> Glyph { Glyph { ch: ' ', synthetic: true } }
    #[test] fn selected_authored_spaces_survive() {
        assert_eq!(selection(&[(&[glyph('A'),glyph(' ')],false)]),Some("A ".into()));
        assert_eq!(selection(&[(&[glyph(' ')],false)]),Some(" ".into()));
        assert_eq!(selection(&[(&[glyph(' '),glyph('A')],false)]),Some(" A".into()));
        assert_eq!(selection(&[]),None);
    }
    #[test] fn generated_gap_and_line_boundaries() {
        assert_eq!(selection(&[(&[glyph('A'),gap()],false)]),Some("A".into()));
        assert_eq!(selection(&[(&[glyph('A'),glyph(' ')],false),(&[glyph('B')],true)]),Some("A B".into()));
        assert_eq!(selection(&[(&[glyph('A'),glyph(' ')],false),(&[glyph('B')],false)]),Some("A \nB".into()));
    }
}
