//! 🧾️ The arguments of one pass and the reading of its Cargo messages.
//! @see https://doc.rust-lang.org/cargo/reference/external-tools.html#artifact-messages

use crate::Json;
use semio_plugin_build_driver_stages::plan::pass_plan::{Package, Pass};
use semio_plugin_describe_emitter::path::{js_order, resolve};
use std::collections::BTreeSet;

fn selection(pass: &Pass) -> Vec<String> {
    ["build", "--locked", "--manifest-path", &pass.manifest].iter().map(|word| word.to_string())
        .chain(pass.packages.iter().flat_map(|row| ["-p".to_owned(), row.name.clone()]))
        .chain(["--lib", "--target", &pass.target, "--profile", &pass.profile].iter().map(|word| word.to_string())).collect()
}

/// 🧾️ The arguments of one pass: every planned package's library, one target, one profile, all failures reported.
pub fn pass_args(pass: &Pass) -> Vec<String> {
    selection(pass).into_iter().chain(["--keep-going", "--message-format=json"].iter().map(|word| word.to_string())).collect()
}

/// 🕸️ The arguments that print one pass's unit graph without compiling anything.
pub fn unit_graph_args(pass: &Pass) -> Vec<String> {
    selection(pass).into_iter().chain(["-Z", "unstable-options", "--unit-graph"].iter().map(|word| word.to_string())).collect()
}

fn strings(value: Option<&Json>) -> Vec<&str> { value.map(Json::as_array).unwrap_or(&[]).iter().filter_map(Json::as_str).collect() }

/// 📦️ The planned package and the component file a `compiler-artifact` message announces for a cdylib; the file under the pass's target directory wins.
pub fn component_artifact<'a>(message: &Json, pass: &'a Pass, target_directory: &str) -> Option<(&'a Package, String)> {
    if message.get("reason").and_then(Json::as_str) != Some("compiler-artifact") || !strings(message.get("target").and_then(|row| row.get("kind"))).contains(&"cdylib") { return None; }
    let wasm = strings(message.get("filenames")).into_iter().filter(|file| file.ends_with(".wasm")).collect::<Vec<_>>();
    let wasm = wasm.iter().find(|file| file.starts_with(target_directory)).or_else(|| wasm.first())?;
    let manifest = resolve(message.get("manifest_path").and_then(Json::as_str)?);
    pass.packages.iter().find(|row| resolve(&row.manifest) == manifest).map(|row| (row, (*wasm).to_owned()))
}

/// ♻️ Counts the units Cargo reported as `fresh`, so a rerun that resumes an interrupted build shows what it kept.
pub fn reused_units(messages: &[Json]) -> usize {
    messages.iter().filter(|message| message.get("reason").and_then(Json::as_str) == Some("compiler-artifact") && message.get("fresh").and_then(Json::as_bool) == Some(true)).count()
}

/// 🎟️ Jobserver clients borrow shared tokens; other compilers consume only slots reserved for their process.
pub fn job_worker_budget(protocol: &str, tokens: u64, reserve: &dyn Fn(u64) -> u64) -> u64 { if protocol == "jobserver" { tokens } else { reserve(tokens) } }

/// ▶️ The identity of a build-script run Cargo announced in a pass for `target`.
pub fn announced_run_identity(package_id: &str, out_directory: &str, target: &str) -> String {
    let platform = out_directory.split(['/', '\\']).any(|part| part == target).then(|| Json::str(target)).unwrap_or(Json::Null);
    Json::arr([Json::str(package_id), Json::str("run-custom-build"), platform]).compact()
}

/// 🪪️ The identity of the unit a `compiler-artifact` message announces for `target`.
pub fn announced_unit_identity(message: &Json, target: &str) -> String {
    let files = strings(message.get("filenames"));
    let sorted = |value: Option<&Json>| { let mut rows = strings(value); rows.sort_by(|left, right| js_order(left, right)); Json::arr(rows.into_iter().map(Json::str)) };
    let platform = files.iter().any(|file| file.split(['/', '\\']).any(|part| part == target)).then(|| Json::str(target)).unwrap_or(Json::Null);
    let text = |value: Option<&Json>| value.and_then(Json::as_str).map_or_else(|| "undefined".to_owned(), str::to_owned);
    Json::arr([Json::str(text(message.get("package_id"))), Json::str(text(message.get("target").and_then(|row| row.get("name")))), sorted(message.get("target").and_then(|row| row.get("kind"))), platform, sorted(message.get("features"))]).compact()
}

/// 📂️ The package directory a local Cargo package id (`path+file://<dir>#…`) names, or none for a registry or git package.
pub fn package_directory(package_id: &str) -> Option<String> {
    let url = package_id.strip_prefix("path+file://")?.split('#').next()?;
    let mut bytes = Vec::new();
    let raw = url.as_bytes();
    let mut at = 0;
    while at < raw.len() {
        if raw[at] == b'%' && raw.get(at + 1..at + 3).is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit)) {
            bytes.push(u8::from_str_radix(std::str::from_utf8(&raw[at + 1..at + 3]).ok()?, 16).ok()?);
            at += 3;
        } else { bytes.push(raw[at]); at += 1; }
    }
    Some(resolve(&String::from_utf8(bytes).ok()?))
}

/// ♻️ The files of one finished pass's `compiler-artifact` announcements that no remaining pass needs: every announced unit whose identity is absent from `live` gives up its outputs and their dep-info, sorted and unique.
pub fn reclaimable_pass_files(messages: &[Json], target: &str, live: &BTreeSet<String>) -> Vec<String> {
    let mut files: Vec<String> = messages.iter().filter(|message| !live.contains(&announced_unit_identity(message, target))).flat_map(|message| strings(message.get("filenames"))).flat_map(|file| {
        let depinfo = match file.rfind('.') { Some(dot) if dot + 1 < file.len() && !file[dot + 1..].contains(['/', '\\']) => format!("{}.d", &file[..dot]), _ => file.to_owned() };
        [file.to_owned(), depinfo]
    }).collect();
    files.sort_by(|left, right| js_order(left, right));
    files.dedup();
    files
}
