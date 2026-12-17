//! ⚖️ Command-position and path classification for the direct tool declarations law.

#[path = "extract.rs"]
pub mod extract;
#[path = "document.rs"]
pub mod document;
#[path = "⌨️command/🦀️.rs"]
pub mod command;

/// 🧰️ A command family and its enforcement class.
pub struct ToolFamily<'a> {
    pub id: &'a str,
    pub commands: Vec<&'a str>,
    pub enforced: bool,
}

/// 🗂️ A named set of repository-relative paths.
pub struct PathRule<'a> {
    pub id: &'a str,
    pub patterns: Vec<&'a str>,
}

/// 🪪️ A path rule restricted to declared tools and contexts.
pub struct Allowance<'a> {
    pub paths: PathRule<'a>,
    pub tools: Vec<&'a str>,
    pub contexts: Vec<&'a str>,
}

/// 📋️ The command and path rules of the authored declarations policy.
pub struct Policy<'a> {
    pub families: Vec<ToolFamily<'a>>,
    pub wrappers: Vec<&'a str>,
    pub wrapper_options: Vec<(&'a str, Vec<&'a str>)>,
    pub shells: Vec<&'a str>,
    pub shell_flags: Vec<&'a str>,
    pub separators: Vec<&'a str>,
    pub repo_payloads: Vec<Vec<&'a str>>,
    pub kinds: Vec<PathRule<'a>>,
    pub exclusions: Vec<PathRule<'a>>,
    pub allowances: Vec<Allowance<'a>>,
}

/// 📍️ One recognized tool in a command position.
pub struct Invocation<'a> {
    pub tool: &'a str,
    pub word: String,
    pub enforced: bool,
}

/// 🚧️ Conditions that prevent returning a complete command classification.
#[derive(Debug, PartialEq, Eq)]
pub enum CommandError {
    Cancelled,
    NestingLimit,
}

#[derive(Clone, Copy)]
enum Glob {
    Literal(char),
    Symbol,
    Segment,
    Tree,
    Directories,
}

fn matches_path(pattern: &str, path: &str) -> bool {
    let mut tokens = Vec::new();
    let mut pattern = pattern.chars().peekable();
    while let Some(part) = pattern.next() {
        tokens.push(match part {
            '*' if pattern.next_if_eq(&'*').is_some() => {
                if pattern.next_if_eq(&'/').is_some() {
                    Glob::Directories
                } else {
                    Glob::Tree
                }
            }
            '*' => Glob::Segment,
            '?' => Glob::Symbol,
            literal => Glob::Literal(literal),
        });
    }
    let path: Vec<_> = path.chars().collect();
    let mut suffix = vec![false; path.len() + 1];
    let mut current = suffix.clone();
    suffix[path.len()] = true;
    for token in tokens.into_iter().rev() {
        current[path.len()] = matches!(token, Glob::Segment | Glob::Tree | Glob::Directories) && suffix[path.len()];
        let mut later_directory = false;
        for (index, &part) in path.iter().enumerate().rev() {
            later_directory |= part == '/' && suffix[index + 1];
            current[index] = match token {
                Glob::Literal(expected) => part == expected && suffix[index + 1],
                Glob::Symbol => part != '/' && suffix[index + 1],
                Glob::Segment => suffix[index] || part != '/' && current[index + 1],
                Glob::Tree => suffix[index] || current[index + 1],
                Glob::Directories => suffix[index] || later_directory,
            };
        }
        std::mem::swap(&mut current, &mut suffix);
    }
    suffix[0]
}

impl PathRule<'_> {
    fn matches(&self, path: &str) -> bool {
        self.patterns.iter().any(|pattern| matches_path(pattern, path))
    }
}

fn base(word: &str) -> &str {
    word.rsplit(['/', '\\']).next().unwrap_or(word)
}

fn assignment(word: &str) -> bool {
    let Some((name, _)) = word.split_once('=') else {
        return false;
    };
    let mut letters = name.bytes();
    letters.next().is_some_and(|first| first.is_ascii_alphabetic() || first == b'_') && letters.all(|letter| letter.is_ascii_alphanumeric() || letter == b'_')
}

fn space(part: char) -> bool {
    matches!(part, '\u{9}'..='\u{d}' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}'
        | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

#[derive(Clone, Copy)]
enum Token<'a> {
    Word(&'a str),
    Separator,
}

fn finish_word<'a>(tokens: &mut Vec<Token<'a>>, text: &'a str, start: &mut Option<usize>, end: usize) {
    if let Some(from) = start.take() {
        tokens.push(Token::Word(&text[from..end]));
    }
}

fn tokenize<'a>(text: &'a str, separators: &[&str], cancelled: &dyn Fn() -> bool) -> Result<Vec<Token<'a>>, CommandError> {
    let (mut quote, mut start, mut index, mut previous) = (None, None, 0, None);
    let mut tokens = Vec::new();
    while index < text.len() {
        if cancelled() {
            return Err(CommandError::Cancelled);
        }
        let rest = &text[index..];
        let part = rest.chars().next().unwrap();
        let following = rest[part.len_utf8()..].chars().next();
        let separator = if let Some(delimiter) = quote {
            if part == '\\' && delimiter == '"' && following.is_some() {
                let escaped = following.unwrap();
                index += part.len_utf8() + escaped.len_utf8();
                previous = Some(escaped);
                continue;
            }
            if part == delimiter {
                quote = None;
            }
            (delimiter == '"' && rest.starts_with("$(")).then_some("$(")
        } else if matches!(part, '\'' | '"') {
            quote = Some(part);
            None
        } else {
            if space(part) {
                finish_word(&mut tokens, text, &mut start, index);
                index += part.len_utf8();
                previous = Some(part);
                continue;
            }
            if part == '#' && start.is_none() && previous.is_none_or(space) {
                break;
            }
            separators.iter().copied().find(|candidate| rest.starts_with(candidate)).filter(|candidate| match *candidate {
                "|" => previous.is_none_or(space) || following.is_none_or(space),
                "{" => following.is_some_and(space),
                "&" => following != Some('>'),
                "(" => start.is_none(),
                _ => true,
            })
        };
        if let Some(separator) = separator {
            finish_word(&mut tokens, text, &mut start, index);
            tokens.push(Token::Separator);
            index += separator.len();
            previous = separator.chars().next_back();
        } else {
            start.get_or_insert(index);
            index += part.len_utf8();
            previous = Some(part);
        }
    }
    finish_word(&mut tokens, text, &mut start, index);
    Ok(tokens)
}

impl<'a> Policy<'a> {
    /// 🏷️ The first kind whose declared path set matches.
    pub fn kind(&self, path: &str) -> Option<&'a str> {
        self.kinds.iter().find(|rule| rule.matches(path)).map(|rule| rule.id)
    }

    /// 🚫️ The first exclusion that covers the path.
    pub fn excluded(&self, path: &str) -> Option<&'a str> {
        self.exclusions.iter().find(|rule| rule.matches(path)).map(|rule| rule.id)
    }

    /// ✅️ The first allowance covering this path, tool and context.
    pub fn allowed(&self, path: &str, tool: &str, context: &str) -> Option<&'a str> {
        self.allowances.iter().find(|rule| (rule.tools.contains(&tool) || rule.tools.contains(&"*")) && rule.contexts.contains(&context) && rule.paths.matches(path)).map(|rule| rule.paths.id)
    }

    /// 🔎️ Classifies command positions without evaluating a shell or running a tool.
    pub fn commands(&self, text: &str, cancelled: &dyn Fn() -> bool) -> Result<Vec<Invocation<'a>>, CommandError> {
        let mut results = Vec::new();
        let mut separators: Vec<_> = self.separators.iter().copied().filter(|part| !part.is_empty()).collect();
        separators.sort_by_key(|part| std::cmp::Reverse(part.len()));
        self.scan(text, &separators, cancelled, 0, &mut results)?;
        Ok(results)
    }

    fn tool(&self, name: &str) -> Option<&ToolFamily<'a>> {
        let suffix = [".exe", ".cmd", ".bat", ".ps1"].into_iter().find(|suffix| name.get(name.len().saturating_sub(suffix.len())..).is_some_and(|end| end.eq_ignore_ascii_case(suffix)));
        let name = suffix.map_or(name, |suffix| &name[..name.len() - suffix.len()]);
        [true, false].into_iter().find_map(|enforced| self.families.iter().rev().find(|family| family.enforced == enforced && family.commands.contains(&name)))
    }

    fn scan(&self, text: &str, separators: &[&str], cancelled: &dyn Fn() -> bool, depth: usize, results: &mut Vec<Invocation<'a>>) -> Result<(), CommandError> {
        if cancelled() {
            return Err(CommandError::Cancelled);
        }
        if depth >= 64 {
            return Err(CommandError::NestingLimit);
        }
        let tokens = tokenize(text, separators, cancelled)?;
        for segment in tokens.split(|token| matches!(token, Token::Separator)) {
            if cancelled() {
                return Err(CommandError::Cancelled);
            }
            let mut words = segment
                .iter()
                .filter_map(|token| match token {
                    Token::Word(word) => Some(*word),
                    Token::Separator => None,
                })
                .peekable();
            while let Some(word) = words.next() {
                let bare = word.trim_matches(['\'', '"']);
                if assignment(word) || word.strip_prefix("$env:").or_else(|| word.strip_prefix('$')).is_some_and(assignment) {
                    continue;
                }
                let name = base(bare);
                if self.wrappers.contains(&name) || matches!(bare, "&" | ".") {
                    let options = self.wrapper_options.iter().find(|(wrapper, _)| *wrapper == name).map(|(_, options)| options);
                    while let Some(&next) = words.peek() {
                        if options.is_some_and(|options| options.contains(&next)) {
                            words.next();
                            words.next();
                        } else if options.is_some() && next.starts_with('-') || name == "env" && assignment(next) {
                            words.next();
                        } else {
                            break;
                        }
                    }
                    continue;
                }
                if let Some(tool) = self.tool(name) {
                    results.push(Invocation { tool: tool.id, word: bare.to_owned(), enforced: tool.enforced });
                } else if self.shells.contains(&name) {
                    while let Some(flag) = words.next() {
                        if self.shell_flags.iter().any(|candidate| flag.eq_ignore_ascii_case(candidate)) {
                            if let Some(payload) = words.next() {
                                let payload = match payload.as_bytes() {
                                    [quote @ (b'\'' | b'"'), .., end] if quote == end => &payload[1..payload.len() - 1],
                                    _ => payload,
                                };
                                self.scan(payload, separators, cancelled, depth + 1, results)?;
                            }
                            break;
                        }
                    }
                } else if name == "repo" {
                    let rest: Vec<_> = words.collect();
                    if let Some(boundary) = rest.iter().position(|word| *word == "--") {
                        let head: Vec<_> = rest[..boundary].iter().copied().filter(|word| !word.starts_with('-')).collect();
                        if self.repo_payloads.iter().any(|prefix| head.starts_with(prefix)) {
                            self.scan(&rest[boundary + 1..].join(" "), separators, cancelled, depth + 1, results)?;
                        }
                    }
                }
                break;
            }
        }
        Ok(())
    }
}
