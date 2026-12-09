//! ⌨️ Subject adapter of the keymap case: the keymap of the dashboard preferences crate and the terminal decoder of the dashboard keys answer the shared vectors in the projection shapes of the TypeScript oracle.
//!
//! @see ./🥒️.feature
//! @see ./🟦️.ts — the oracle adapter (Ajv, Node readline and an independent builder), whose projections these are
//! @see ../../⚙️preferences/⌨️keymap/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_framework_repo_dashboard_preferences::keymap::{Keymap, KeySpec, Scope};
    use semio_framework_repo_dashboard_terminal_keys::spec_of;
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_ui_tui_core::event::Event;
    use semio_ui_tui_terminal::ansi::AnsiParser;
    use std::collections::BTreeMap;

    const VECTORS: &str = "shared://⌨️keymap/🔣️.json";

    /// 🔤️ A text value.
    fn text(value: &str) -> Json { Json::String(value.to_string()) }

    /// 🗂️ An object of members.
    fn object(members: Vec<(String, Json)>) -> Json { Json::Object(members) }

    /// 📚️ The members of an array value.
    fn list(value: Option<&Json>) -> Vec<Json> { if let Some(Json::Array(items)) = value { items.clone() } else { Vec::new() } }

    /// 🔤️ The string a JSON value holds.
    fn string(value: &Json) -> String { if let Json::String(text) = value { text.clone() } else { String::new() } }

    /// 🎯️ The scope a vector names.
    fn scope(name: &str) -> Result<Scope, String> { Scope::ALL.into_iter().find(|scope| scope.as_str() == name).ok_or_else(|| format!("no scope {name}")) }

    /// 🕹️ What each probe of a vector resolves to.
    fn resolved(keymap: &Keymap, probes: &[Json]) -> Result<Json, String> {
        let mut actions = Vec::new();
        for probe in probes {
            let key = KeySpec::parse(&probe.str("key"))?;
            actions.push(keymap.resolve(scope(&probe.str("scope"))?, &key).map_or(Json::Null, text));
        }
        Ok(Json::Array(actions))
    }

    /// 🧮️ The overrides a vector names.
    fn overrides(value: Option<&Json>) -> BTreeMap<String, Vec<String>> {
        match value {
            Some(Json::Object(members)) => members.iter().map(|(id, keys)| (id.clone(), list(Some(keys)).iter().map(string).collect())).collect(),
            _ => BTreeMap::new(),
        }
    }

    /// 🧩️ What one folded keymap resolves and how many customizations it ignored.
    fn folded(prefix: &str, changes: &BTreeMap<String, Vec<String>>, probes: &[Json]) -> Result<Json, String> {
        let (keymap, problems) = Keymap::build(prefix, changes);
        Ok(object(vec![("resolved".into(), resolved(&keymap, probes)?), ("problems".into(), Json::Number(problems.len() as f64))]))
    }

    /// 🔡️ Key spellings fold into one canonical key with a readable label, and texts that name no key are refused.
    pub fn key_spellings(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(VECTORS)?;
        let mut spellings = Vec::new();
        for row in list(document.get("spellings")) {
            let spec = row.str("spec");
            let key = KeySpec::parse(&spec)?;
            let round_trip = KeySpec::parse(&key.to_string()).is_ok_and(|again| again == key);
            spellings.push((spec, object(vec![("canonical".into(), text(&key.to_string())), ("label".into(), text(&key.label())), ("roundTrip".into(), Json::Bool(round_trip))])));
        }
        let rejected = list(document.get("rejected")).iter().map(string).map(|word| { let refused = KeySpec::parse(&word).is_err(); (word, Json::Bool(refused)) }).collect();
        Ok(Outcome::projection(object(vec![("spellings".into(), object(spellings)), ("rejected".into(), object(rejected))])))
    }

    /// 📦️ The shipped keymap as data: scopes, actions and canonical keys.
    pub fn keymap_is_data(_ctx: &Context<'_>) -> Result<Outcome, String> {
        let keymap = Keymap::defaults();
        let mut scopes = Vec::new();
        let (mut typing, mut once, mut seen, mut conflict_free) = (Vec::new(), true, Vec::new(), true);
        for place in Scope::ALL {
            let mut rows = Vec::new();
            for binding in keymap.bindings(place) {
                rows.push(object(vec![("action".into(), text(&binding.action)), ("keys".into(), Json::Array(binding.keys.iter().map(|key| text(&key.to_string())).collect()))]));
                if seen.contains(&binding.id()) { once = false; }
                seen.push(binding.id());
                if place != Scope::Prefix && binding.keys.iter().any(KeySpec::is_plain_printable) { typing.push(text(&binding.id())); }
                for key in &binding.keys {
                    if keymap.resolve(place, key) != Some(binding.action.as_str()) || keymap.is_prefix(key) { conflict_free = false; }
                }
            }
            scopes.push((place.as_str().to_string(), Json::Array(rows)));
        }
        Ok(Outcome::projection(object(vec![
            ("prefix".into(), text(&keymap.prefix().to_string())),
            ("scopes".into(), object(scopes)),
            ("conflictFree".into(), Json::Bool(conflict_free)),
            ("actionsOnce".into(), Json::Bool(once)),
            ("typingKeysInDirectScopes".into(), Json::Array(typing)),
        ])))
    }

    /// 🧮️ Customizations folded over the defaults, resolved per probe, with the problems they raised.
    pub fn customizations_fold(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(VECTORS)?;
        let defaults = document.get("defaults").ok_or("the vectors carry no defaults")?;
        let mut rows = vec![("defaults".to_string(), folded(&defaults.str("prefix"), &BTreeMap::new(), &defaults.array("resolve"))?)];
        for case in list(document.get("cases")) { rows.push((case.str("name"), folded(&case.str("prefix"), &overrides(case.get("overrides")), &case.array("resolve"))?)); }
        Ok(Outcome::projection(object(rows)))
    }

    /// 🧭️ Every action keeps a key under a customized prefix and three customized bindings.
    pub fn every_action_reachable(_ctx: &Context<'_>) -> Result<Outcome, String> {
        let changes: BTreeMap<String, Vec<String>> = [("prefix.detach", "n"), ("view.back", "q"), ("window.close-window", "ctrl+q")].into_iter().map(|(id, key)| (id.to_string(), vec![key.to_string()])).collect();
        let (keymap, _) = Keymap::build("ctrl+a", &changes);
        let label = |place: Scope, action: &str| keymap.keys_label(place, action).map_or(Json::Null, |words| text(&words));
        let mut unreachable = Vec::new();
        for place in Scope::ALL { for action in keymap.actions(place) { if keymap.keys_label(place, &action).is_none_or(|words| words.is_empty()) { unreachable.push(text(&format!("{}.{action}", place.as_str()))); } } }
        let labels = vec![("prefix.send-prefix".into(), label(Scope::Prefix, "send-prefix")), ("prefix.split-right".into(), label(Scope::Prefix, "split-right")), ("window.close-window".into(), label(Scope::Window, "close-window"))];
        Ok(Outcome::projection(object(vec![("unreachable".into(), Json::Array(unreachable)), ("labels".into(), object(labels))])))
    }

    /// 📟️ Terminal bytes decoded by the terminal parser into keymap spellings.
    pub fn terminal_bytes(ctx: &Context<'_>) -> Result<Outcome, String> {
        let document = ctx.input_json(VECTORS)?;
        let mut rows = Vec::new();
        for row in list(document.get("terminal")) {
            let bytes: Vec<u8> = list(row.get("bytes")).iter().map(|byte| if let Json::Number(number) = byte { *number as u8 } else { 0 }).collect();
            let mut parser = AnsiParser::new();
            let mut events = Vec::new();
            parser.feed(&bytes, &mut events);
            let specs = events.iter().filter_map(|event| if let Event::Key(key) = event { spec_of(key).map(|spec| text(&spec.to_string())) } else { None }).collect();
            rows.push((bytes.iter().map(u8::to_string).collect::<Vec<_>>().join(","), Json::Array(specs)));
        }
        Ok(Outcome::projection(object(rows)))
    }
}

/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("key-spellings", subject::key_spellings)
        .subject("keymap-is-data", subject::keymap_is_data)
        .subject("customizations-fold", subject::customizations_fold)
        .subject("every-action-reachable", subject::every_action_reachable)
        .subject("terminal-bytes", subject::terminal_bytes);
    built
}
