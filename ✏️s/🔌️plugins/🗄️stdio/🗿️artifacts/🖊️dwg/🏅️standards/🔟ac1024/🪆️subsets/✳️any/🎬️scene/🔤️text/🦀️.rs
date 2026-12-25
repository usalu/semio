//! 🔤️ DWG text control codes and MTEXT inline formatting reduced to styled runs.
//! [MTEXT format codes](https://ezdxf.readthedocs.io/en/stable/dxfentities/mtext.html)

use crate::scene::style::Paint;

/// 🔤️ One uniformly styled piece of a text line.
#[derive(Clone, Debug, PartialEq)]
pub struct DwgTextRun {
    pub text: String,
    pub font: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub overline: bool,
    pub color: Option<[f64; 4]>,
    pub height_factor: f64,
}

impl Default for DwgTextRun {
    fn default() -> Self {
        Self { text: String::new(), font: String::new(), bold: false, italic: false, underline: false, overline: false, color: None, height_factor: 1.0 }
    }
}

fn special(chars: &[char], at: usize) -> Option<(char, usize)> {
    if chars.get(at) != Some(&'%') || chars.get(at + 1) != Some(&'%') {
        return None;
    }
    let code = *chars.get(at + 2)?;
    match code.to_ascii_lowercase() {
        'c' => Some(('Ø', 3)),
        'd' => Some(('°', 3)),
        'p' => Some(('±', 3)),
        '%' => Some(('%', 3)),
        _ => {
            let digits: String = chars[at + 2..].iter().take(3).take_while(|c| c.is_ascii_digit()).collect();
            let value = digits.parse::<u32>().ok()?;
            Some((char::from_u32(value)?, 2 + digits.len()))
        }
    }
}

fn unicode(chars: &[char], at: usize) -> Option<(char, usize)> {
    if chars.get(at) != Some(&'\\') || chars.get(at + 1) != Some(&'U') || chars.get(at + 2) != Some(&'+') {
        return None;
    }
    let digits: String = chars.get(at + 3..at + 7)?.iter().collect();
    Some((char::from_u32(u32::from_str_radix(&digits, 16).ok()?)?, 7))
}

struct Writer {
    lines: Vec<Vec<DwgTextRun>>,
    style: DwgTextRun,
}

impl Writer {
    fn push(&mut self, character: char) {
        let line = self.lines.last_mut().expect("one line");
        match line.last_mut() {
            Some(run) if DwgTextRun { text: String::new(), ..run.clone() } == self.style => run.text.push(character),
            _ => line.push(DwgTextRun { text: character.to_string(), ..self.style.clone() }),
        }
    }
}

/// 🔤️ Runs of a single-line TEXT value: `%%c %%d %%p %%% %%nnn %%u %%o` and `\U+XXXX`.
pub fn text_runs(value: &str) -> Vec<DwgTextRun> {
    let chars: Vec<char> = value.chars().collect();
    let mut writer = Writer { lines: vec![Vec::new()], style: DwgTextRun::default() };
    let mut at = 0;
    while at < chars.len() {
        if chars[at] == '%' && chars.get(at + 1) == Some(&'%') && matches!(chars.get(at + 2), Some('u' | 'U' | 'o' | 'O')) {
            if matches!(chars[at + 2], 'u' | 'U') {
                writer.style.underline = !writer.style.underline;
            } else {
                writer.style.overline = !writer.style.overline;
            }
            at += 3;
        } else if let Some((character, used)) = special(&chars, at).or_else(|| unicode(&chars, at)) {
            writer.push(character);
            at += used;
        } else {
            if !chars[at].is_control() {
                writer.push(chars[at]);
            }
            at += 1;
        }
    }
    writer.lines.swap_remove(0)
}

/// 📰️ The lines of an MTEXT value: paragraphs, groups, font, height, colour, underline and stacking codes.
pub fn mtext_lines(value: &str, text_height: f64) -> Vec<Vec<DwgTextRun>> {
    let chars: Vec<char> = value.chars().collect();
    let mut writer = Writer { lines: vec![Vec::new()], style: DwgTextRun::default() };
    let mut groups = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        if let Some((character, used)) = special(&chars, at).or_else(|| unicode(&chars, at)) {
            writer.push(character);
            at += used;
            continue;
        }
        let character = chars[at];
        at += 1;
        match character {
            '{' => groups.push(writer.style.clone()),
            '}' => writer.style = groups.pop().unwrap_or_default(),
            '\n' => writer.lines.push(Vec::new()),
            '^' if chars.get(at) == Some(&'J') => {
                writer.lines.push(Vec::new());
                at += 1;
            }
            '^' if matches!(chars.get(at), Some('I' | 'M')) => {
                writer.push(' ');
                at += 1;
            }
            '\\' => {
                let Some(&code) = chars.get(at) else { break };
                at += 1;
                let mut argument = || {
                    let end = chars[at..].iter().position(|c| *c == ';').map_or(chars.len(), |end| at + end);
                    let text: String = chars[at..end].iter().collect();
                    at = (end + 1).min(chars.len());
                    text
                };
                match code {
                    'P' | 'X' | 'N' => writer.lines.push(Vec::new()),
                    '\\' | '{' | '}' => writer.push(code),
                    '~' => writer.push('\u{a0}'),
                    'L' => writer.style.underline = true,
                    'l' => writer.style.underline = false,
                    'O' => writer.style.overline = true,
                    'o' => writer.style.overline = false,
                    'K' | 'k' => {}
                    'f' | 'F' => {
                        let text = argument();
                        let mut parts = text.split('|');
                        writer.style.font = parts.next().unwrap_or_default().to_string();
                        for flag in parts {
                            match flag.split_at_checked(1) {
                                Some(("b", on)) => writer.style.bold = on == "1",
                                Some(("i", on)) => writer.style.italic = on == "1",
                                _ => {}
                            }
                        }
                    }
                    'H' => {
                        let text = argument();
                        let relative = text.ends_with(['x', 'X']);
                        if let Ok(height) = text.trim_end_matches(['x', 'X']).parse::<f64>() {
                            if relative {
                                writer.style.height_factor *= height;
                            } else if text_height > 0.0 {
                                writer.style.height_factor = height / text_height;
                            }
                        }
                    }
                    'C' => writer.style.color = argument().parse::<u16>().ok().filter(|index| (1..256).contains(index) && *index != 7).map(|index| Paint::index(index).color),
                    'c' => writer.style.color = argument().parse::<u32>().ok().map(|bgr| Paint::packed(bgr.swap_bytes() >> 8).color),
                    'S' => {
                        for character in argument().chars() {
                            writer.push(match character {
                                '^' | '#' => '/',
                                other => other,
                            });
                        }
                    }
                    'A' | 'Q' | 'T' | 'W' | 'p' => {
                        argument();
                    }
                    other => writer.push(other),
                }
            }
            other if !other.is_control() => writer.push(other),
            _ => writer.push(' '),
        }
    }
    writer.lines
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
