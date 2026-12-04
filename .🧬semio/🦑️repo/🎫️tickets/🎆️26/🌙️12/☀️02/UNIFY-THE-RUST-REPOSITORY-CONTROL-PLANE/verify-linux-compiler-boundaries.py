"""🧪 Verify every selected first-party source envelope before booting the managed Linux compiler."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tomllib
from urllib.parse import unquote, urlsplit

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = Path(sys.argv[1]).resolve(strict=True)
label = sys.argv[2]
platform = sys.argv[3] if len(sys.argv) > 3 else "linux"
assert platform in {"linux","windows"}
architecture, target_env, family = ("aarch64","gnu","unix") if platform=="linux" else ("x86_64","msvc","windows")
assert label.isascii() and label.replace("-", "").isalnum()
tools = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
deps = generated / "entry/debug/deps"
work = generated / f"{platform}-boundaries-{label}"
work.mkdir(exist_ok=True)
target = "aarch64-unknown-linux-gnu" if platform=="linux" else "x86_64-pc-windows-msvc"
env = dict(os.environ, RUSTC=str(tools / "rustc"), CARGO_HOME=str(generated / "cargo-home"),
           CARGO_TARGET_DIR=str(work / "target"), RUSTC_WRAPPER="", RUSTC_WORKSPACE_WRAPPER="")
repo = os.environ.get("SEMIO_TOOL_REPO") or "repo"
bun = [repo, "tools", "exec", "--light", "bun", "--", ticket / "audit-native-source-envelope.mjs"]

def capture(command, file, cwd=source, environment=env):
    with file.open("wb") as stream:
        subprocess.run(command, cwd=cwd, env=environment, stdout=stream, check=True, timeout=180)

def library(name):
    return max(deps.glob(f"lib{name}-*.rlib"), key=lambda path: path.stat().st_mtime)

plan = work / "plan.json"
profile = work / "profile.json"
cfg = work / "cfg.json"
kernel_flags = ["-Z", "threads=1", "-C", "linker-features=+lld", "-C", "link-self-contained=+linker",
                "-Z", "unstable-options"] if platform=="linux" else []
capture([*bun, "--cargo-profile", source, target], profile, cwd=ticket.parents[6])
configuration = json.loads(profile.read_text())
selectors = [word for value in configuration["selectors"] for word in ("--config", value)]
capture([tools / "cargo", "-Z", "unstable-options", "build", "--unit-graph", "--locked", "--offline",
         "--profile", configuration["plan"]["profile"], *selectors, "--target", target,
         "-p", "semio-framework-repo-cli", "--bin", "repo"], plan,
        environment=dict(env, CARGO_ENCODED_RUSTFLAGS="\x1f".join(kernel_flags)))
facts = json.loads(plan.read_text())
cache = {}
selected = {}
for index, unit in enumerate(facts["units"]):
    package = unit["pkg_id"]
    if not package.startswith("path+file:"):
        continue
    location = Path(unquote(urlsplit(package.removeprefix("path+")).path))
    if not location.is_relative_to(source):
        continue
    settings = unit["profile"]
    arguments = ["--edition=" + unit["target"]["edition"]]
    for key in ("opt_level", "panic", "debuginfo", "codegen_units", "debug_assertions", "overflow_checks"):
        value = settings[key]
        if value is not None:
            value = str(value).lower() if isinstance(value, bool) else str(value)
            arguments.append("-C" + key.replace("_", "-") + "=" + value)
    if "proc-macro" in unit["target"]["kind"]:
        arguments.append("--crate-type=proc-macro")
    if unit["mode"] == "test":
        arguments.append("--test")
    key = tuple(arguments)
    if key not in cache:
        result = subprocess.run([tools / "rustc", "--print", "cfg", "--target", target,
                                 *arguments, *kernel_flags], cwd=source, env=env,
                                stdout=subprocess.PIPE, text=True, check=True, timeout=30)
        cache[key] = result.stdout.splitlines()
    selected[index] = cache[key]
cfg.write_text(json.dumps(selected))

base = source / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
manifest_dirs = {
    "semio-framework-repo-cli": base / "⌨️cli/📦️packages/🦀️rust",
    "semio-framework-repo-mcp": base / "🔌️mcp/📦️packages/🦀️rust",
}
outputs = {}
for name, manifest in manifest_dirs.items():
    folder = work / name
    folder.mkdir(exist_ok=True)
    binary = folder / "generator"
    out = folder / "out"
    out.mkdir(exist_ok=True)
    supplied = dict(env, CARGO_MANIFEST_DIR=str(manifest), OUT_DIR=str(out), TARGET=target,
                    CARGO_CFG_TARGET_OS=platform, CARGO_CFG_TARGET_ENV=target_env, CARGO_CFG_TARGET_ARCH=architecture)
    supplied["CARGO_CFG_"+family.upper()] = ""
    declaration = tomllib.loads((manifest / "Cargo.toml").read_text())
    dependencies = []
    for alias, policy in declaration.get("build-dependencies", {}).items():
        package = policy.get("package", alias) if isinstance(policy, dict) else alias
        extern = alias.replace("-", "_")
        dependencies.extend(["--extern", f"{extern}={library(package.replace('-', '_'))}"])
    subprocess.run([tools / "rustc", f"--edition={declaration['package']['edition']}", manifest / "build.rs",
                    "-L", f"dependency={deps}", *dependencies, "-o", binary],
                   cwd=manifest, env=supplied, check=True, timeout=60)
    capture([binary], folder / "generator.log", manifest, supplied)
    outputs[name] = str(out)

record = work / "generated.json"
record.write_text(json.dumps(outputs))
output = work / "audit.json"
capture([*bun, plan, source, platform, architecture, "--project-ui", cfg, record], output, cwd=ticket.parents[6])
rows = json.loads(output.read_text())
assert isinstance(rows, list) and len(rows) == len(selected) > 200
assert {row["index"] for row in rows} == set(selected)
violations = [row for row in rows if row.get("excess") or row.get("error") or row.get("missingGenerated")]
print(json.dumps({"units": len(rows), "violations": [{key: value for key, value in row.items() if key != "inventory"}
       for row in violations]}, ensure_ascii=False))
sys.exit(bool(violations))
