//! 🔎️ Rust raw process primitives and authored process funnels.

use super::{
    ensure_open, rust_source::{declarations, single_argument, Source},
    source_text::{commands, shell_body},
    resolve, scope, words, Allowlist, Cancelled, Form, Language, Registry, Scope, Observation,
};
use semio_framework_rust_syntax::tokens::{self, Kind, Token};

fn word(part: char) -> bool {
    part.is_ascii_alphanumeric() || part == '_'
}

fn marked(text: &str, marker: &str) -> bool {
    text.match_indices(marker).any(|(start, _)| !text[..start].chars().next_back().is_some_and(word)
        && !text[start + marker.len()..].starts_with(word))
}

fn funnel_argument(tokens: &[Token<'_>], pairs: &[Option<usize>], open: usize, wanted: usize) -> Option<(usize, usize)> {
    let close = pairs[open]?;
    let mut at = open + 1;
    let mut start = tokens[open].byte_end;
    let mut number = 0;
    while at <= close {
        let token = &tokens[at];
        if matches!(token.text, "," | ")") {
            if number == wanted {
                return Some((start, token.byte_start));
            }
            number += 1;
            start = token.byte_end;
        }
        at = if matches!(token.text, "(" | "{" | "[") { pairs[at]? + 1 } else { at + 1 };
    }
    None
}

/// 🧪️ Captures Rust raw process calls, including unknown and dynamic programs.
pub fn scan<'a>(path: &'a str, text: &str, registry: &Registry<'_>, allowlist: &'a Allowlist, cancelled: &dyn Fn() -> bool) -> Result<Vec<Observation<'a>>, Cancelled> {
    ensure_open(cancelled)?;
    let name = path.rsplit('/').next().unwrap_or_default();
    if !words(&registry.scan["extensions"]["rust"]).any(|suffix| name.ends_with(suffix)) {
        return Ok(Vec::new());
    }
    let tokens = tokens::tokens(text);
    let pairs = tokens::token_pairs(&tokens);
    let source = Source::new(text, &tokens, cancelled).ok_or(Cancelled)?;
    let aliases = declarations(&source, &tokens, cancelled).ok_or(Cancelled)?;
    let process = ["std::process", "tokio::process", "async_std::process"].iter().any(|marker| marked(text, marker));
    let process = process && super::values(&registry.scan["callees"]).any(|row| row["language"] == "rust" && row["name"] == "Command::new");
    let test_at = text.find("#[cfg(test)]");
    let mut observations = Vec::new();
    let mut add = |token: &Token<'_>, callee, form, program| observations.push(Observation {
        path, line: token.line, language: Language::Rust, callee, form, program,
        scope: if test_at.is_some_and(|start| token.byte_start >= start) { Scope::Test } else { scope(path, registry) },
    });
    if process {
        for (at, tokens_at) in tokens.windows(4).enumerate() {
            ensure_open(cancelled)?;
            let [command, separator, method, opening] = [&tokens_at[0], &tokens_at[1], &tokens_at[2], &tokens_at[3]];
            if command.kind != Kind::Identifier || command.text != "Command" || separator.text != "::"
                || method.text != "new" || opening.text != "(" || &text[command.byte_start..method.byte_end] != "Command::new"
            {
                continue;
            }
            let Some(close) = single_argument(&tokens, &pairs, at + 3) else { continue };
            let closing = &tokens[close];
            let expression = source.masked(opening.byte_end, closing.byte_start);
            let program = resolve(&expression, registry, |name| Ok(aliases.get(name).map(|right| right.as_str().into())))?;
            let base = program.rsplit(['/', '\\']).next().unwrap_or_default();
            if words(&registry.scan["shellWrappers"]).any(|name| name == base) {
                let end = text[closing.byte_start..].char_indices().nth(400).map_or(text.len(), |(offset, _)| closing.byte_start + offset);
                let rest = source.masked(closing.byte_start, end);
                let rest = String::from_utf16_lossy(&rest.encode_utf16().take(400).collect::<Vec<_>>());
                if let Some(body) = shell_body(&rest, cancelled).ok_or(Cancelled)? {
                    let mut words = commands(&body).peekable();
                    if words.peek().is_some() {
                        for word in words {
                            ensure_open(cancelled)?;
                            add(command, "Command::new", Form::Shell, word.to_owned());
                        }
                        continue;
                    }
                }
            }
            add(command, "Command::new", Form::Spawn, program);
        }
    }
    for funnel in allowlist.funnels.iter().filter(|row| row.language == Language::Rust) {
        for (at, window) in tokens.windows(2).enumerate() {
            ensure_open(cancelled)?;
            if window[0].text != funnel.name || window[1].text != "(" {
                continue;
            }
            let previous = text[..window[0].byte_start].chars().next_back();
            if previous.is_some_and(|part| word(part) || matches!(part, '$' | '.'))
                || at > 0 && tokens[at - 1].text == "fn"
            {
                continue;
            }
            let expression = funnel_argument(&tokens, &pairs, at + 1, funnel.argument)
                .map(|(start, end)| source.masked(start, end)).unwrap_or_default();
            add(&window[0], &funnel.name, Form::Funnel, resolve(&expression, registry, |name| Ok(aliases.get(name).map(|right| right.as_str().into())))?);
        }
    }
    observations.sort_by(|left, right| left.line.cmp(&right.line)
        .then_with(|| left.callee.encode_utf16().cmp(right.callee.encode_utf16())));
    Ok(observations)
}
