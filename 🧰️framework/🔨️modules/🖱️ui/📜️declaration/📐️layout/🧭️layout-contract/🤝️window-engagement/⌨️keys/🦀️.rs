//! ⌨️ What typed text and single keys mean while a window runs a keyed tool: the twin of `🖱️ui/🔨️modules/⌨️engagement-keys/🟦️.ts`, proved by the same fixture.

use super::WindowEngagementPossible;
use std::collections::HashMap;

/// 🎯️ Where a keydown lands: a text field, a focused interactive control, the viewport, or other window chrome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngagementKeySurface {
    Typing,
    Control,
    Viewport,
    Window,
}

/// 🎹️ One keydown, its key named as the DOM names it (`"Enter"`, `"Tab"`, `" "` or the produced character).
#[derive(Clone, Copy, Debug, Default)]
pub struct EngagementKeyEvent<'a> {
    pub key: &'a str,
    pub ctrl: bool,
    pub meta: bool,
    pub alt: bool,
    pub shift: bool,
}

/// 📨️ What a keydown asks the engagement to do; `Ignore` swallows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngagementKeyCommand {
    Select(String),
    Draft(String),
    Submit(String),
    Ignore,
}

/// 🔢️ The value of a typed number with a decimal point or comma, or `None` for any other text.
pub fn engagement_number(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    let unsigned = trimmed.strip_prefix('-').unwrap_or(trimmed);
    let separators = unsigned.chars().filter(|character| matches!(character, '.' | ',')).count();
    let digits = unsigned.chars().filter(char::is_ascii_digit).count();
    if digits == 0 || separators > 1 || digits + separators != unsigned.chars().count() {
        return None;
    }
    trimmed.replace(',', ".").parse().ok().filter(|value: &f64| value.is_finite())
}

/// 🆔️ The keybinding control id under which a user rebinds or unbinds one option's chords.
pub fn engagement_shortcut_control_id(option_id: &str) -> String {
    let mut segment = String::new();
    for (index, part) in option_id.split(|character: char| !character.is_ascii_alphanumeric()).filter(|part| !part.is_empty()).enumerate() {
        let mut characters = part.chars();
        if let Some(first) = characters.next() {
            segment.push(if index == 0 { first.to_ascii_lowercase() } else { first.to_ascii_uppercase() });
            segment.extend(characters);
        }
    }
    format!("engagement.{segment}")
}

/// 🔑️ Whether any option binds a chord, which makes the engagement a keyed tool.
pub fn engagement_is_keyed(options: &[WindowEngagementPossible]) -> bool {
    options.iter().any(|option| option.shortcut.as_deref().is_some_and(|shortcut| !shortcut.is_empty()))
}

/// 🎹️ Matches the produced character, so a bracket typed with Option or AltGr counts like a plain one.
fn matches_chord(event: EngagementKeyEvent<'_>, chord: &str) -> bool {
    let produced = event.key.to_lowercase();
    if event.meta || produced != chord {
        return false;
    }
    let single = chord.chars().count() == 1;
    if single && !chord.chars().all(char::is_alphanumeric) {
        return !event.ctrl || event.alt;
    }
    !event.ctrl && !event.alt && (single || !event.shift)
}

/// 🔎️ The option whose effective chords the event types.
pub fn engagement_shortcut_option<'a>(event: EngagementKeyEvent<'_>, options: &'a [WindowEngagementPossible], overrides: &HashMap<String, String>) -> Option<&'a WindowEngagementPossible> {
    options.iter().find(|option| {
        option.shortcut.as_deref().is_some_and(|shortcut| {
            let chords = overrides.get(&engagement_shortcut_control_id(&option.id)).map_or(shortcut, String::as_str);
            chords.split(',').map(|chord| chord.trim().to_lowercase()).any(|chord| !chord.is_empty() && matches_chord(event, &chord))
        })
    })
}

/// ↩️ The option that takes a running tool one step back: the one bound to Backspace.
pub fn engagement_step_back_option(options: &[WindowEngagementPossible]) -> Option<&WindowEngagementPossible> {
    options.iter().find(|option| option.shortcut.as_deref().is_some_and(|shortcut| shortcut.split(',').any(|chord| chord.trim().eq_ignore_ascii_case("backspace"))))
}

/// 🖱️ The option a right-click in the viewport of a running tool takes: the one the tool binds to the right button,
/// else the one that steps back (bound to Backspace). Without either a right-click ends the tool.
pub fn engagement_context_option(options: &[WindowEngagementPossible]) -> Option<&WindowEngagementPossible> {
    options.iter().find(|option| option.detail.as_deref().is_some_and(|detail| detail.eq_ignore_ascii_case("rightclick"))).or_else(|| engagement_step_back_option(options))
}

/// 🧭️ Typed text wins over keys: a digit, minus, point or comma starts a value, and while text exists
/// Enter submits it, Backspace erases from it and Escape drops it. Otherwise a bound chord acts at once.
/// Enter and Backspace are left to a focused control, and Tab is taken in the viewport only. Enter and
/// Backspace without a bound transition are swallowed so they cannot reach a global shortcut; an unbound
/// Escape is left to the shell, which ends the tool. Undo (`mod+z`) steps the tool back and reaches the document only
/// where the tool has no step to take back.
pub fn engagement_key_command(session_active: bool, draft: &str, options: &[WindowEngagementPossible], surface: EngagementKeySurface, overrides: &HashMap<String, String>, event: EngagementKeyEvent<'_>) -> Option<EngagementKeyCommand> {
    if !session_active || surface == EngagementKeySurface::Typing || !engagement_is_keyed(options) {
        return None;
    }
    let key = event.key;
    if draft.is_empty() && (event.meta || event.ctrl) && !event.alt && !event.shift && key.eq_ignore_ascii_case("z") {
        return engagement_step_back_option(options).map(|option| EngagementKeyCommand::Select(option.id.clone()));
    }
    if key == " " || (matches!(key, "Enter" | "Backspace") && surface == EngagementKeySurface::Control) {
        return None;
    }
    let arrow = key.starts_with("Arrow");
    if arrow && surface == EngagementKeySurface::Control {
        return None;
    }
    let accelerated = event.meta || (event.ctrl && !event.alt);
    let printable = key.chars().count() == 1 && !accelerated;
    if !draft.is_empty() {
        if arrow && engagement_number(draft).is_some() {
            return engagement_shortcut_option(event, options, overrides).map(|option| EngagementKeyCommand::Select(option.id.clone()));
        }
        return match key {
            "Enter" => Some(EngagementKeyCommand::Submit(draft.to_string())),
            "Backspace" => {
                let mut text = draft.to_string();
                text.pop();
                Some(EngagementKeyCommand::Draft(text))
            }
            "Escape" => Some(EngagementKeyCommand::Draft(String::new())),
            _ => printable.then(|| EngagementKeyCommand::Draft(format!("{draft}{key}"))),
        };
    }
    if printable && key.chars().all(|character| character.is_ascii_digit() || matches!(character, '-' | '.' | ',')) {
        return Some(EngagementKeyCommand::Draft(key.to_string()));
    }
    if key == "Tab" && (surface != EngagementKeySurface::Viewport || event.shift) {
        return None;
    }
    if let Some(option) = engagement_shortcut_option(event, options, overrides) {
        return Some(EngagementKeyCommand::Select(option.id.clone()));
    }
    (matches!(key, "Enter" | "Backspace") && !accelerated && !event.alt).then_some(EngagementKeyCommand::Ignore)
}

/// 🧹️ Keeps only letters and digits of an action name or query, PascalCased per word.
pub fn normalize_engagement_action_text(text: &str) -> String {
    let characters: Vec<char> = text.chars().collect();
    let mut words: Vec<String> = Vec::new();
    let mut current = String::new();
    for (index, &character) in characters.iter().enumerate() {
        let decimal = character == '.' && index > 0 && characters[index - 1].is_ascii_digit() && characters.get(index + 1).is_some_and(char::is_ascii_digit);
        if (!character.is_alphanumeric() && !decimal) || (character.is_uppercase() && !current.is_empty()) {
            if !current.is_empty() {
                words.push(std::mem::take(&mut current));
            }
        }
        if character.is_alphanumeric() || decimal {
            current.push(character);
        }
    }
    words.push(current);
    words.iter().map(|word| {
        let mut rest = word.chars();
        rest.next().map_or_else(String::new, |first| first.to_uppercase().chain(rest.flat_map(char::to_lowercase)).collect())
    }).collect()
}

/// 🏅️ Exact key, then exact label, then label, key and id prefixes, then any substring; `-1` for no match and for numbers.
pub fn engagement_rank_score(query: &str, option: &WindowEngagementPossible) -> i32 {
    let typed = query.trim().to_lowercase();
    if typed.is_empty() || engagement_number(&typed).is_some() {
        return -1;
    }
    let detail = option.detail.as_deref().unwrap_or("").to_lowercase();
    if detail == typed {
        return 5000;
    }
    let needle = normalize_engagement_action_text(query).to_lowercase();
    if needle.is_empty() {
        return -1;
    }
    let label = normalize_engagement_action_text(&option.label).to_lowercase();
    let id = option.id.to_lowercase();
    let length = |text: &str| i32::try_from(text.chars().count()).unwrap_or(i32::MAX);
    if label == needle {
        4000
    } else if label.starts_with(&needle) {
        3000 - length(&label)
    } else if detail.starts_with(&needle) {
        2000 - length(&detail)
    } else if id.starts_with(&needle) {
        1000 - length(&id)
    } else if format!("{label} {detail} {id}").contains(&needle) {
        500
    } else {
        -1
    }
}

/// 🔎️ The options a query selects, best first; an empty query keeps the program's own order.
pub fn filter_engagement_options<'a>(query: &str, options: &'a [WindowEngagementPossible]) -> Vec<&'a WindowEngagementPossible> {
    if query.trim().is_empty() {
        return options.iter().collect();
    }
    let mut scored: Vec<(i32, &WindowEngagementPossible)> = options.iter().map(|option| (engagement_rank_score(query, option), option)).filter(|(score, _)| *score >= 0).collect();
    scored.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    scored.into_iter().map(|(_, option)| option).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
