"""🧪️ Compile the exact finite Go suite child with one admitted archive-backed probe."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile

repo = Path.cwd()
lane = Path(sys.argv[1]).resolve(strict=True)
compiler = Path(sys.argv[2]).resolve(strict=True)
sdk = Path(sys.argv[3]).resolve(strict=True)
ticket = Path(__file__).resolve().parent
units = repo / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units"
worker = units / "🐹️go/🪆️suite-port/🦀️.rs"
go = units / "🐹️go/🦀️.rs"
unit_policy = units / "🔣️.json"
interrupt = units.parents[2] / "⌨️cli/🧭️repo-cli/🔖️version/📣️interrupt/🦀️.rs"
assert interrupt.is_file(), interrupt
port = units / "⌨️command/🚏️plan/🔣️.json"
outputs = [path for path in sorted(lane.glob("*/*/out")) if path.is_dir()]
if any(lane.glob("*.rlib")):
    outputs.append(lane)
archives = {path.name: path for directory in outputs for path in directory.iterdir() if path.suffix == ".rlib"}
identities = {
    "serde": "840d814a47448221",
    "serde_json": "456b6909a53a04c5",
    "semio_framework_hash": "506ac8cc54f113db",
    "semio_framework_schema_validator": "46f6f121e0d19dcd",
    "semio_framework_filesystem_workspace": "ce78423b5bfdfe3e",
    "semio_framework_process_identity": "4164d5464678a468",
}
for identity, fingerprint in identities.items():
    archive = archives[f"lib{identity}-{fingerprint}.rlib"]
    sidecar = archive.with_suffix(".rmeta.semio-deps")
    assert sidecar.is_file(), f"missing dependency receipt for {archive.name}"
    for path, _ in json.loads(sidecar.read_text())["dependencies"]:
        name = path.rsplit("-", 1)[0]
        if name in identities:
            assert path == f"{name}-{identities[name]}", f"dependency mismatch: {path}"

source = f"""
extern crate self as semio_framework_repo_library_build_unit_planner;
#[path="{go}"]
mod go;
#[path="{worker}"]
mod worker;
static POLICY: std::sync::LazyLock<serde_json::Value> =
    std::sync::LazyLock::new(|| serde_json::from_str(include_str!("{unit_policy}")).unwrap());
const CANCELLED: i32 = 130;
fn unavailable() -> i32 {{ 75 }}
fn directory(path: &str) -> &str {{ path.rsplit_once('/').map_or("", |(dir, _)| dir) }}
pub use go::overlay::{{suite as go_suite_plan, Limits as GoOverlayLimits}};
pub mod admitted {{
    static PORT: std::sync::LazyLock<serde_json::Value> =
        std::sync::LazyLock::new(|| serde_json::from_str(include_str!("{port}")).unwrap());
    pub fn port() -> &'static serde_json::Value {{ &PORT["definitions"]["Worker"]["const"] }}
}}
#[path="{interrupt}"]
mod interrupt;
pub mod repo_cli {{
    pub mod script_runtime {{
        pub fn observe_cancellation() -> Option<impl Fn() -> bool + Send + Sync> {{
            let observer = crate::interrupt::Interrupt::new()?;
            if std::env::var("SEMIO_GO_SUITE_TEST_READY").as_deref() == Ok("1") {{
                eprintln!("Go suite observing cancellation");
            }}
            Some(move || observer.interrupted())
        }}
    }}
}}
fn main() {{
    let argv: Vec<_> = std::env::args_os().skip(1).collect();
    std::process::exit(worker::try_run(&argv).unwrap_or(2))
}}
"""
schema = json.loads(port.read_text())
assert "maximumGoOverlayEntries" in schema["definitions"]["Worker"]["const"]
with tempfile.TemporaryDirectory(prefix="w", dir=ticket / "🗑️generated") as work:
    scratch = Path(work).resolve()
    src = scratch / "main.rs"
    args = scratch / "rustc-args"
    exe = scratch / "suite"
    src.write_text(source)
    env = {**os.environ, "SDKROOT": str(sdk), "SEMIO_TEST_ARTIFACT_DIR": str(scratch), "TMPDIR": str(scratch),
           "TMP": str(scratch), "TEMP": str(scratch)}
    syslib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    arguments = ["--edition=2021", "-Adead_code", str(src), "-o", str(exe), "-Zunstable-options", "-Clinker-flavor=darwin-lld",
                 "-Clinker=" + str(syslib.parent / "bin/rust-lld")]
    for identity, fingerprint in identities.items():
        archive = archives[f"lib{identity}-{fingerprint}.rlib"]
        for extension in (".rlib", ".rmeta"):
            arguments.append(f"--extern={identity}={archive.with_suffix(extension)}")
    arguments.extend(f"-Ldependency={path}" for path in outputs)
    args.write_text("\n".join(arguments) + "\n", encoding="utf-8")
    subprocess.run([compiler, "@" + str(args)], check=True, env=env)
    subprocess.run(["repo", "tools", "exec", "--tool=semio", "--language=en", "--light", f"--cwd={repo}", "bun", "--",
                    str(ticket / "held-go-suite-worker.ts"), str(exe), str(scratch)], cwd=repo, env=env, check=True)
