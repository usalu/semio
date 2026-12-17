"""🧪 Exercise the exact selected-source observation with the frozen filesystem workspace."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

lane = Path(sys.argv[1]).resolve(strict=True)
modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
source = modules / "⌨️cli/🧭️repo-cli/🏃️script-runtime/selected_source.rs"
graph = modules / "📚️library/🏗️build/🕸️graph"
schema = graph / "🏭️native-producer/🧬️schema/task-overlay.json"
fixture = graph / "🔍️projection/🧪️tests/managed-closure-owner.json"
live = graph / "🔍️projection/🧪️tests/live-fresh-closure-boundary.json"
policy = graph / "🏭️native-producer/targets.rs"
compiler = Path(os.environ["SEMIO_SCOPED_INPUTS_RUSTC"]).resolve(strict=True)
sdk = os.environ.get("SEMIO_SCOPED_INPUTS_MACOS_SDK")
source_text = source.read_text()
script_basename = "📜️script.ts"
assert "pub fn script_basename() -> &'static str { &RULES.script }" in policy.read_text()
parts = [source_text[source_text.index(a):source_text.index(b)] for a, b in [
    ("fn bound(", "fn registry_error("), ("struct Source {", "fn generator_contracts("),
]]
law = r"""
#[test]
fn managed_noop_observes_script_and_refuses_platform_sidecars() {
    let path = std::env::temp_dir();
    let fixture: Value = serde_json::from_str(include_str!(env!("MANAGED_FIXTURE"))).unwrap();
    let root = path.join("app");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("project.json"), fixture["app"].to_string()).unwrap();
    let script_path = root.join(targets::script_basename());
    std::fs::write(&script_path, fixture["script"].as_str().unwrap()).unwrap();
    let workspace = Workspace::new(&path).unwrap();
    assert!(matches!(Source::observe(&workspace, "app", "app/project.json", false, &|| false), Err(HeadError::Unsupported)));
    let (manifest, _, script) = Source::observe(&workspace, "app", "app/project.json", true, &|| false).unwrap();
    let script = script.unwrap();
    assert!(manifest.matches(&workspace, &|| false));
    assert!(script.matches(&workspace, &|| false));
    assert_eq!(script.digest, sha256_hex(fixture["script"].as_str().unwrap().as_bytes()));
    std::fs::write(&script_path, "throw 2;").unwrap();
    assert!(!script.matches(&workspace, &|| false));
    std::fs::remove_file(&script_path).unwrap();
    assert!(!script.matches(&workspace, &|| false));
    std::fs::write(&script_path, fixture["script"].as_str().unwrap()).unwrap();
    std::fs::write(root.join("Cargo.toml"), fixture["cargo"].as_str().unwrap()).unwrap();
    assert!(!manifest.matches(&workspace, &|| false));
    assert!(matches!(Source::observe(&workspace, "app", "app/project.json", true, &|| false), Err(HeadError::Unsupported)));
    assert!(matches!(Source::observe(&workspace, "app", "app/project.json", true, &|| true), Err(HeadError::Cancelled)));
}

#[test]
fn observes_authored_python_managed_script_and_rust_generator_sidecar() {
    let root = std::env::current_dir().unwrap().canonicalize().unwrap();
    let registry: Value = serde_json::from_str(&std::fs::read_to_string("📋️build-owners.json").unwrap()).unwrap();
    let live: Value = serde_json::from_str(include_str!(env!("MANAGED_LIVE"))).unwrap();
    let workspace = Workspace::new(&root).unwrap();
    for spec in live["owners"].as_array().unwrap() {
        let row = registry["owners"].as_array().unwrap().iter().find(|row| row["name"] == spec["name"]).unwrap();
        let directory = row["root"].as_str().unwrap();
        let declaration = row["manifest"].as_str().unwrap();
        if spec["cargo"].is_string() {
            assert!(matches!(Source::observe(&workspace, directory, declaration, true, &|| false), Err(HeadError::Unsupported)));
            for (file, field, limit) in [("Cargo.toml", "cargo", "declarationBytes"), (targets::script_basename(), "script", "managedScriptBytes")] {
                let file = format!("{directory}/{file}");
                let facts = workspace.entry_facts(&file, &|| false).unwrap().unwrap();
                let (source, _) = Source::from_facts(&workspace, &file, facts, Vec::new(), bound(limit), &|| false).unwrap();
                assert_eq!(source.digest, spec[field].as_str().unwrap());
            }
        } else {
            let (manifest, _, script) = Source::observe(&workspace, directory, declaration, true, &|| false).unwrap();
            assert_eq!(manifest.digest, spec["declared"].as_str().unwrap());
            assert_eq!(script.unwrap().digest, spec["script"].as_str().unwrap());
        }
    }
}
"""

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(prefix="managed-custody-", dir=generated) as work:
        scratch = Path(work).resolve()
        unit = scratch / "unit.rs"
        exe = scratch / ("probe.exe" if os.name == "nt" else "probe")
        prefix = r"""
use semio_framework_filesystem_workspace::{EntryFacts, IndexedRead, Workspace};
use semio_framework_hash::sha256_hex;
use serde_json::Value;
use std::sync::LazyLock;
static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!(env!("MANAGED_SCHEMA"))).unwrap());
#[derive(Clone, Copy, Debug)]
enum HeadError { Unsupported, Cancelled, Changed }
mod targets { pub fn script_basename() -> &'static str { env!("MANAGED_SCRIPT") } }
"""
        unit.write_text(prefix + "\n".join(parts) + law, encoding="utf-8")
        env = {**os.environ, "MANAGED_SCHEMA": str(schema.resolve()), "MANAGED_FIXTURE": str(fixture.resolve()),
               "MANAGED_LIVE": str(live.resolve()), "MANAGED_SCRIPT": script_basename,
               "TMPDIR": str(scratch), "TMP": str(scratch), "TEMP": str(scratch)}
        flags = ["--test", "--edition=2021", str(unit), "-o", str(exe)]
        for crate in ("semio_framework_filesystem_workspace", "semio_framework_hash", "serde_json"):
            archive = next(path for path in sorted(lane.glob(f"*/*/out/lib{crate}-*.rlib")) if path.stem.endswith("-" + path.parent.parent.name))
            flags.extend(f"--extern={crate}={item}" for item in (archive, archive.with_suffix(".rmeta")))
        flags += ["-Ldependency=" + str(folder) for folder in sorted(lane.glob("*/*/out")) if folder.is_dir()]
        if sdk:
            env["SDKROOT"] = str(Path(sdk).resolve(strict=True))
            location = subprocess.run([compiler, "--print", "target-libdir"], capture_output=True, text=True, check=True)
            link = Path(location.stdout.splitlines()[-1]).parent / "bin/rust-lld"
            flags += ["-Zunstable-options", "-Clinker-flavor=darwin-lld", "-Clinker=" + str(link)]
        args = scratch / "args"
        args.write_text("\n".join(flags) + "\n", encoding="utf-8")
        subprocess.run([compiler, "@" + str(args)], check=True, env=env)
        raise SystemExit(subprocess.run([exe, "--nocapture"], check=False, env=env).returncode)
finally:
    try:
        generated.rmdir()
    except OSError:
        pass
