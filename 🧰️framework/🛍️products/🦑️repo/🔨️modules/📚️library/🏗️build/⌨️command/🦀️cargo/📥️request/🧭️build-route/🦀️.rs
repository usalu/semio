//! 🏗 The declared workspace build: `repo cargo build --configuration=<c> --target=<t> --packages=<p>[,<p>...] [--] <workspace>` is the Cargo ingress request `--store=shared --configuration=<c> -- build --locked --target <t> --message-format=json-render-diagnostics --manifest-path <workspace>/Cargo.toml -p <p>...`, the one command the fleet operation `cargo build` runs on a worker; its JSON artifact report on the standard output names the `.wasm` files the worker returns through the content store.
//! @see ../🧬️schema/build-route.json
//! @see ../🧪️tests/build-route.json

use serde_json::Value;
use std::sync::LazyLock;

static ROUTE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../🧬️schema/build-route.json")).expect("build route")["const"].clone());

fn text(name: &str) -> &'static str { ROUTE[name].as_str().unwrap_or_else(|| panic!("build route {name}")) }
fn list(name: &str) -> impl Iterator<Item = &'static str> { ROUTE[name].as_array().unwrap_or_else(|| panic!("build route {name}")).iter().filter_map(Value::as_str) }

fn below_checkout(workspace: &str) -> bool {
    let drive = workspace.as_bytes().get(..2).is_some_and(|pair| pair[0].is_ascii_alphabetic() && pair[1] == b':');
    !drive && !workspace.starts_with('/') && !workspace.starts_with('-') && !workspace.contains('\\') && !workspace.chars().any(char::is_control) && workspace.trim_end_matches('/').split('/').all(|part| !part.is_empty() && part != "..")
}

fn package_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    (1..=100).contains(&bytes.len()) && bytes[0].is_ascii_alphanumeric() && bytes.iter().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

/// 🏗 The Cargo ingress request of a workspace build, `None` when `args` are no build request (another first word, an unknown, missing or repeated option, a configuration or target outside the declared ones, an invalid, repeated or too many packages, no or several workspaces, a workspace outside the checkout).
pub fn expand(args: &[&str]) -> Option<Vec<String>> {
    let (verb, rest) = args.split_first()?;
    if *verb != text("verb") { return None; }
    let (mut configuration, mut target, mut packages, mut workspace): (Option<&str>, Option<&str>, Option<&str>, Option<&str>) = (None, None, None, None);
    let mut words = rest.iter().copied();
    while let Some(word) = words.next() {
        if word == text("delimiter") {
            let path = words.next().filter(|path| below_checkout(path))?;
            if workspace.is_some() || words.next().is_some() { return None; }
            workspace = Some(path.trim_end_matches('/'));
            break;
        }
        let (name, value) = word.split_once('=').map_or((word, None), |(name, value)| (name, Some(value)));
        let slot = match name {
            name if name == text("configurationFlag") && value.is_some() => &mut configuration,
            name if name == text("targetFlag") && value.is_some() => &mut target,
            name if name == text("packagesFlag") && value.is_some() => &mut packages,
            _ if value.is_none() && workspace.is_none() && below_checkout(word) => { workspace = Some(word.trim_end_matches('/')); continue; }
            _ => return None,
        };
        if slot.replace(value?).is_some() { return None; }
    }
    let (configuration, target, workspace) = (configuration?, target?, workspace?);
    if !list("configurations").any(|known| known == configuration) || !list("targets").any(|known| known == target) { return None; }
    let names: Vec<&str> = packages?.split(text("packageSeparator")).collect();
    if names.len() > ROUTE["maximumPackages"].as_u64()? as usize || !names.iter().all(|name| package_name(name)) { return None; }
    for (at, name) in names.iter().enumerate() { if names[..at].contains(name) { return None; } }
    let mut request = vec![format!("--store={}", text("store")), format!("{}={}", text("configurationFlag"), configuration), text("delimiter").to_owned()];
    request.extend(list("cargo").map(str::to_owned));
    request.extend([text("targetFlag").to_owned(), target.to_owned(), text("report").to_owned(), text("manifestFlag").to_owned(), format!("{workspace}/{}", text("manifest"))]);
    for name in names { request.extend([text("packageFlag").to_owned(), name.to_owned()]); }
    Some(request)
}

#[cfg(test)]
#[test]
fn the_vectors_of_the_independent_oracle_are_what_the_route_expands() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("../🧪️tests/build-route.json")).expect("vectors");
    assert!(rows.len() >= 10);
    for row in rows {
        let args: Vec<&str> = row["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap()).collect();
        let expected = row["expand"].as_array().map(|words| words.iter().map(|word| word.as_str().unwrap().to_owned()).collect::<Vec<_>>());
        assert_eq!(expand(&args), expected, "{}", row["name"]);
    }
}
