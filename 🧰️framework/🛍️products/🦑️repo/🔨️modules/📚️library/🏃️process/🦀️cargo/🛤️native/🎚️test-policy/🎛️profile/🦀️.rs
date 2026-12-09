//! 🎛️ The Cargo profile table of a native test or lint build, rendered as the `--config profile.<mode>.<key>=<value>` selectors the TypeScript renderer (`renderCargoProfileConfigurationV1`, native role, host target) emits for the same workspace, from the same authored data: the settings of `🎚️mode/🦀️profile/🧬️schema` and the package constraints of `🎚️mode/🦀️profile/📋️constraints`.
//! @see ../../../../../🏗️build/🎚️mode/🦀️profile/🟦️.ts

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static PROTOCOL: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../../../../🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json")).expect("profile policy schema")["definitions"]["PolicyProtocol"]["const"].clone());
static CONSTRAINTS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json")).expect("profile constraints"));

fn declares_workspace(text: &str) -> bool { text.lines().any(|line| line.trim() == "[workspace]") }

/// 🏠 The repository-relative manifest of the workspace a manifest belongs to: the manifest its `package.workspace` names, else the nearest ancestor manifest that declares `[workspace]`, else the manifest itself.
pub fn workspace_owner(root: &Path, manifest: &Path) -> Option<String> {
    let text = std::fs::read_to_string(manifest).ok()?;
    let own = manifest.parent()?;
    let chosen: PathBuf = if let Some(path) = semio_framework_toml_syntax::string_field(&text, "package", "workspace") {
        let target = own.join(path);
        if target.file_name().is_some_and(|name| name == "Cargo.toml") { target } else { target.join("Cargo.toml") }
    } else if declares_workspace(&text) { manifest.to_path_buf() } else {
        own.ancestors().skip(1).map(|directory| directory.join("Cargo.toml")).find(|candidate| std::fs::read_to_string(candidate).is_ok_and(|body| declares_workspace(&body))).unwrap_or_else(|| manifest.to_path_buf())
    };
    let normalized = chosen.components().fold(PathBuf::new(), |mut path, part| { match part { std::path::Component::ParentDir => { path.pop(); } std::path::Component::CurDir => {} other => path.push(other.as_os_str()) } path });
    let relative = normalized.strip_prefix(root).ok()?;
    Some(relative.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/"))
}

/// 🧾 The selectors of one workspace owner and mode, in the order of the TypeScript renderer. An owner without authored constraints (an isolated workspace) gets the mode table alone.
pub fn selectors_for(owner: &str, mode: &str) -> Vec<String> {
    let group = CONSTRAINTS["owners"][owner].as_str().filter(|group| *group != "isolated");
    let repository = group.is_some();
    let prototype = mode == "prototype";
    let release_native = !prototype && repository;
    let mut target = PROTOCOL["settings"][format!("{mode}-native")].clone();
    if release_native && PROTOCOL["nativeReleaseLtoOffOwners"].as_array().is_some_and(|owners| owners.iter().any(|row| row == owner)) { target["lto"] = json!("off"); }
    let host = &PROTOCOL["settings"][format!("{mode}-host")];
    let prefix = format!("profile.{mode}");
    let mut selectors = Vec::new();
    let mut append = |key: String, value: Value| selectors.push(format!("{prefix}.{key}={value}"));
    let level = |settings: &Value| if settings["optLevel"] == "s" { json!("s") } else { json!(settings["optLevel"].as_str().and_then(|text| text.parse::<u64>().ok())) };
    if prototype { append("inherits".into(), json!("dev")); }
    append("opt-level".into(), level(&target));
    append("debug".into(), target["debug"].clone());
    append("codegen-units".into(), target["codegenUnits"].clone());
    append("incremental".into(), target["incremental"].clone());
    append("lto".into(), target["lto"].clone());
    append("debug-assertions".into(), json!(prototype));
    append("overflow-checks".into(), json!(prototype));
    append("strip".into(), json!(if prototype { "none" } else { "debuginfo" }));
    append("trim-paths".into(), json!("object"));
    append("build-override.opt-level".into(), level(host));
    append("build-override.debug".into(), host["debug"].clone());
    append("build-override.codegen-units".into(), host["codegenUnits"].clone());
    append("build-override.incremental".into(), host["incremental"].clone());
    if let (Some(group), true) = (group, prototype) {
        let mut rows: std::collections::BTreeMap<&str, u64> = std::collections::BTreeMap::new();
        for row in CONSTRAINTS["groups"][group]["native"].as_array().into_iter().flatten() {
            if let (Some(package), Some(level)) = (row["package"].as_str(), row["optLevel"].as_str().and_then(|text| text.parse().ok())) { rows.insert(package, level); }
        }
        for (package, level) in rows { append(format!("package.{}.opt-level", json!(package)), json!(level)); }
    }
    if release_native {
        for row in PROTOCOL["nativeReleaseCodegenOverrides"].as_array().into_iter().flatten().filter(|row| row["owner"] == owner) {
            append(format!("package.{}.codegen-units", row["package"]), row["codegenUnits"].clone());
        }
    }
    selectors
}

/// 🎛️ The selectors a native build of `manifest` under `root` needs in `mode`; `None` when the workspace owner cannot be determined.
pub fn selectors(root: &Path, manifest: &Path, mode: &str) -> Option<Vec<String>> {
    Some(selectors_for(&workspace_owner(root, &manifest.canonicalize().ok()?)?, mode))
}

#[cfg(test)]
#[test]
fn selectors_equal_the_typescript_renderer() {
    let cases: Value = serde_json::from_str(&std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/🧫️fixtures/profile-selectors.json")).expect("selector fixture")).unwrap();
    for case in cases.as_array().unwrap() {
        let rendered: Vec<String> = case["selectors"].as_array().unwrap().iter().map(|row| row.as_str().unwrap().to_owned()).collect();
        assert_eq!(selectors_for(case["owner"].as_str().unwrap(), case["mode"].as_str().unwrap()), rendered, "{} {}", case["mode"], case["owner"]);
    }
}

#[cfg(test)]
#[test]
fn a_compiling_step_carries_the_selectors_before_the_libtest_separator() {
    use super::{invocation_arguments, Step};
    let step = |phase: &str, args: &[&str]| Step { phase: phase.to_owned(), args: args.iter().map(|word| (*word).to_owned()).collect(), budget_ms: 0, capture: false };
    let selectors = vec!["profile.prototype.inherits=\"dev\"".to_owned()];
    let built = invocation_arguments(&step("build", &["test", "--no-run", "--profile", "prototype"]), &selectors);
    assert_eq!(built, ["test", "--no-run", "--profile", "prototype", "--locked", "--offline", "--config", "profile.prototype.inherits=\"dev\""]);
    let asserted = invocation_arguments(&step("assert", &["test", "--profile", "prototype", "--", "--test-threads", "2"]), &selectors);
    assert_eq!(asserted, ["test", "--profile", "prototype", "--locked", "--offline", "--config", "profile.prototype.inherits=\"dev\"", "--", "--test-threads", "2"]);
    let prebuilt = step("assert", &["nextest", "run", "--binaries-metadata", "m.json"]);
    assert_eq!(invocation_arguments(&prebuilt, &selectors), prebuilt.args);
}
