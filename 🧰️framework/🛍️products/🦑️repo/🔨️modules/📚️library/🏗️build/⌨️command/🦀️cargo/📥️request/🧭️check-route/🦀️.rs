//! 🧭 The declared workspace check: `repo cargo check [--configuration=<c>] [--lib] [--bins] [--tests] <workspace>` is the Cargo ingress request `--store=shared --configuration=<c> -- check --keep-going <switches> --manifest-path <workspace>/Cargo.toml`, the one command the fleet operation `cargo check` runs on a worker, so a leaf workspace of the checkout is checked without any caller spelling the delimiter, the store or the manifest.
//! @see ../🧬️schema/check-route.json
//! @see ../🧪️tests/check-route.json

use serde_json::Value;
use std::sync::LazyLock;

static ROUTE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../🧬️schema/check-route.json")).expect("check route")["const"].clone());

fn text(name: &str) -> &'static str { ROUTE[name].as_str().unwrap_or_else(|| panic!("check route {name}")) }
fn list(name: &str) -> impl Iterator<Item = &'static str> { ROUTE[name].as_array().unwrap_or_else(|| panic!("check route {name}")).iter().filter_map(Value::as_str) }

/// 📍 Accepts checkout-relative workspace directories with forward slashes.
fn below_checkout(workspace: &str) -> bool {
    let drive = workspace.as_bytes().get(..2).is_some_and(|pair| pair[0].is_ascii_alphabetic() && pair[1] == b':');
    !drive && !workspace.starts_with('/') && !workspace.starts_with('-') && !workspace.contains('\\') && !workspace.chars().any(char::is_control) && workspace.trim_end_matches('/').split('/').all(|part| !part.is_empty() && part != "..")
}

/// 🧭 The Cargo ingress request of a workspace check, `None` when `args` are no check request (another first word, an unknown or repeated option, no or several workspaces, a workspace outside the checkout): the ingress then reads them as they are. Without any of the declared switches every one of them is checked.
pub fn expand(args: &[&str]) -> Option<Vec<String>> {
    let (verb, rest) = args.split_first()?;
    if *verb != text("verb") { return None; }
    let (mut configuration, mut workspace, mut chosen): (Option<&str>, Option<&str>, Vec<&str>) = (None, None, Vec::new());
    let mut words = rest.iter().copied();
    while let Some(word) = words.next() {
        if word == text("delimiter") {
            let path = words.next().filter(|path| below_checkout(path))?;
            if workspace.is_some() || words.next().is_some() { return None; }
            workspace = Some(path.trim_end_matches('/'));
            break;
        }
        let (name, value) = word.split_once('=').map_or((word, None), |(name, value)| (name, Some(value)));
        if name == text("configurationFlag") {
            let value = value.or_else(|| words.next()).filter(|value| !value.is_empty() && !value.starts_with('-'))?;
            if configuration.replace(value).is_some() { return None; }
        } else if value.is_none() && list("switches").any(|switch| switch == name) {
            if chosen.contains(&name) { return None; }
            chosen.push(name);
        } else if workspace.is_none() && below_checkout(word) {
            workspace = Some(word.trim_end_matches('/'));
        } else {
            return None;
        }
    }
    let workspace = workspace?;
    let switches: Vec<&str> = list("switches").filter(|switch| chosen.is_empty() || chosen.contains(switch)).collect();
    let mut request = vec![format!("{}={}", "--store", text("store")), format!("{}={}", text("configurationFlag"), configuration.unwrap_or(text("defaultConfiguration"))), text("delimiter").to_owned()];
    request.extend(list("cargo").map(str::to_owned));
    request.extend(switches.into_iter().map(str::to_owned));
    request.extend([text("manifestFlag").to_owned(), format!("{workspace}/{}", text("manifest"))]);
    Some(request)
}

#[cfg(test)]
#[test]
fn the_vectors_of_the_independent_oracle_are_what_the_route_expands() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("../🧪️tests/check-route.json")).expect("vectors");
    assert!(rows.len() >= 10);
    for row in rows {
        let args: Vec<&str> = row["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap()).collect();
        let expected = row["expand"].as_array().map(|words| words.iter().map(|word| word.as_str().unwrap().to_owned()).collect::<Vec<_>>());
        assert_eq!(expand(&args), expected, "{}", row["name"]);
    }
}
