//! 🧷️ Repository path matching for the authored process-tool registry.

pub const TOOLS_MODULE: &str = "🧰️framework/🔨️modules/🏃️process/🧰️tools/**";

#[derive(Clone, Copy)]
enum Glob {
    Literal(char),
    Segment,
    Tree,
    Directories,
}

fn line_terminator(part: char) -> bool {
    matches!(part, '\r' | '\n' | '\u{2028}' | '\u{2029}')
}

/// 🧷️ Matches paths with the tool registry's JavaScript wildcard and literal rules.
pub fn matches_path(pattern: &str, path: &str) -> bool {
    let Some(first) = pattern.find('*') else {
        return pattern == path;
    };
    if !path.starts_with(&pattern[..first]) {
        return false;
    }

    let mut parts = pattern.chars().peekable();
    let mut tokens = Vec::new();
    while let Some(part) = parts.next() {
        tokens.push(match part {
            '*' if parts.next_if_eq(&'*').is_some() => {
                if parts.next_if_eq(&'/').is_some() {
                    Glob::Directories
                } else {
                    Glob::Tree
                }
            }
            '*' => Glob::Segment,
            literal => Glob::Literal(literal),
        });
    }

    let path: Vec<_> = path.chars().collect();
    let mut suffix = vec![false; path.len() + 1];
    let mut current = suffix.clone();
    suffix[path.len()] = true;
    for token in tokens.into_iter().rev() {
        current[path.len()] = !matches!(token, Glob::Literal(_)) && suffix[path.len()];
        let mut later_directory = false;
        for (index, &part) in path.iter().enumerate().rev() {
            let dot = !line_terminator(part);
            later_directory = (part == '/' && suffix[index + 1]) || (dot && later_directory);
            current[index] = match token {
                Glob::Literal(expected) => part == expected && suffix[index + 1],
                Glob::Segment => suffix[index] || (part != '/' && current[index + 1]),
                Glob::Tree => suffix[index] || (dot && current[index + 1]),
                Glob::Directories => suffix[index] || later_directory,
            };
        }
        std::mem::swap(&mut current, &mut suffix);
    }
    suffix[0]
}
