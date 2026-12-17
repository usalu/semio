from pathlib import Path
from subprocess import run
from json import loads
from os import environ
import sys

workspace = Path.cwd()
lane = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
out.mkdir(exist_ok=True)
modules = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
installer = modules / "💻️client/🔌️mcp/📥️installation/🧬️generation/🦀️.rs"
by_name = {}
archive_pattern = "lib*" if globals().get("retained_flat", False) else "*/*/out/lib*"
for path in sorted(p for p in lane.glob(archive_pattern) if p.suffix in (".rmeta", ".dylib", ".dll", ".so")):
    by_name[path.stem[3:]] = path


def dependencies(path):
    sidecar = path.with_name(path.name + ".semio-deps")
    return [key for key, _ in loads(sidecar.read_text())["dependencies"]] if sidecar.exists() else []


def cached(name):
    return next(p for key, p in by_name.items() if key.startswith(name + "-") and
                p.suffix == ".rmeta" and p.with_suffix(".rlib").is_file())


def stage(paths):
    seen = set()
    while paths:
        path = paths.pop()
        if path in seen:
            continue
        seen.add(path)
        paths.extend(by_name[key] for key in dependencies(path) if key in by_name)
        for link_from in (path, path.with_suffix(".rlib")):
            if link_from.is_file() and not (out / link_from.name).is_symlink():
                (out / link_from.name).symlink_to(link_from)
    return seen


def extern(name, path):
    return ["--extern", f"{name}={path}"]


def split(name, path):
    return extern(name, out / path.name) + extern(name, out / path.with_suffix(".rlib").name)


def rustc(name, source, artifact, flags):
    run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "--crate-name", name,
         "-C", "opt-level=3", "-C", "codegen-units=1", "-L", str(out), *flags,
         str(source), "-o", str(artifact)], check=True)
    return artifact


validator = cached("semio_framework_schema_validator")
seen = stage([validator])
json = next((p for p in sorted(seen) if p.name.startswith("libserde_json-")), None) or cached("serde_json")
hasher = next((p for p in sorted(seen) if p.name.startswith("libsemio_framework_hash-")), None) or cached("semio_framework_hash")
stage(list(by_name.values()))
installer_flags = [*split("semio_framework_schema_validator", validator),
                   *split("serde_json", json), *split("semio_framework_hash", hasher)]
installed = rustc("semio_framework_repo_installation", installer,
                  out / "libsemio_framework_repo_installation.rlib",
                  ["--crate-type=rlib", *installer_flags])
front = rustc("semio_framework_repo_mcp_front", modules / "🔌️mcp/🛡️front/🦀️.rs",
              out / "libsemio_framework_repo_mcp_front.rlib", ["--crate-type=rlib"])
def serde_core(path):
    identity = next((name for name in dependencies(path) if name.startswith("serde_core-")), None)
    if identity is not None:
        return identity
    from re import search, MULTILINE
    metadata = run(["repo", "tools", "exec", "--light", "rustc", "--", "-Zls=root", str(path)],
                   check=True, capture_output=True, text=True).stdout
    return search(r"^\d+ (serde_core-\S+) hash ", metadata, MULTILINE).group(1)


core = serde_core(json)
serde = next(path for key, path in by_name.items() if key.startswith("serde-") and path.suffix == ".rmeta"
             and path.with_suffix(".rlib").is_file() and serde_core(path) == core)
profile = rustc("semio_framework_repo_profile", modules / "📚️library/🏗️build/⏱️profile/🦀️.rs",
                out / "libsemio_framework_repo_profile.rlib",
                ["--crate-type=rlib", *split("serde", serde), *split("serde_json", json)])
installation = extern("semio_framework_repo_installation", installed)
dispatcher = modules / "⌨️cli/🚦️dispatcher/🦀️.rs"
flags = [*installation, *extern("semio_framework_repo_mcp_front", front), *extern("semio_framework_repo_profile", profile)]
for name, strip in (("thin", ["-C", "strip=symbols"]), ("thin-unstripped", [])):
    artifact = rustc("repo_dispatch", dispatcher, out / name, [*flags, *strip])
    print(f"{name} {artifact.stat().st_size} bytes", flush=True)
for name, text, flags in [
    ("publish", """use semio_framework_repo_installation::{InstallSource, Platform, Store};
use std::path::Path;
fn main() -> std::io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let release_digest = (args[3] != "-").then_some(args[3].as_str());
    let store = Store::open(Path::new(&args[0]), Platform::host())?;
    let selected = store.publish(InstallSource {
        frontend: Path::new(&args[1]), frontend_digest: &args[2], release_digest,
        mode: if release_digest.is_some() { "release" } else { "prototype" },
    }, |_| Ok(()))?;
    println!("{}", selected.id);
    Ok(())
}
""", installation),
    ("fake", """use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
fn main() {
    let mut args = std::env::args_os().skip(1);
    match args.next().and_then(|value| value.into_string().ok()).as_deref() {
        Some("record") => {
            println!("{}", std::env::var("SEMIO_REPO_MCP_CLIENT").unwrap());
            for arg in args {
                println!("{}", arg.as_bytes().iter().map(|value| format!("{value:02x}")).collect::<String>());
            }
            std::process::exit(37);
        }
        Some("wait") => {
            println!("ready {}", std::process::id());
            io::stdout().flush().unwrap();
            std::thread::sleep(std::time::Duration::from_secs(30));
        }
        _ => std::process::exit(2),
    }
}
""", []),
]:
    source = out / (name + ".rs")
    source.write_text(text)
    rustc(name, source, out / name, flags)

tests = rustc("semio_framework_repo_installation", installer, out / "core-tests",
              ["--test", *installer_flags])
run([tests, "dispatch::command::tests"], check=True,
    env={**environ, "SEMIO_TEST_ARTIFACT_DIR": str(out.parent)})
