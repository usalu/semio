"""🔁 Checks reinstall routing with an independent SQLite model and the pinned Rust source."""
from pathlib import Path
import json
import os
import runpy
import sqlite3
import subprocess
import sys
import tempfile

TICKET = Path(__file__).parent
SUPPORT = runpy.run_path(str(TICKET / "doctor-attachment-lease-probe.py"))
ROOT = SUPPORT["LIBRARY"] / "🏗️build/⌨️command/🛂️admission"
POLICY = ROOT / "🧬️schema/🔁️reinstall.json"
VECTORS = ROOT / "🧪️tests/🔁️reinstall/🔣️.json"


def model():
    data = json.loads(VECTORS.read_text(encoding="utf-8"))["routeCases"]
    con = sqlite3.connect(":memory:")
    for row in data["cases"]:
        prior = row["last"] or {}
        result = con.execute(
            """select case
                when :held then 'running'
                when :age < :minimum then 'debounced'
                when :snapshot = :prior and :ok then 'settled-ok'
                when :snapshot = :prior then 'settled-failed'
                else 'start'
              end, case when :held or coalesce(:age < :minimum, 0) then 0 else 1 end""",
            {"held": row["held"], "age": prior.get("ageSeconds"), "minimum": data["minimumIntervalSeconds"],
             "snapshot": row["snapshot"], "prior": prior.get("snapshot"), "ok": prior.get("ok")},
        ).fetchone()
        assert result == (row["route"], row["readsSnapshot"]), row["name"]
    print(f"{len(data['cases'])} reinstall route vectors matched SQLite", flush=True)


def part(source, start, end):
    return source[source.index(start):source.index(end)]


def native():
    release, compiler, linker, sdk = (Path(arg).resolve(strict=True) for arg in sys.argv[1:5])
    lease = SUPPORT["library_path"](release, "semio_framework_process_lease_transaction")
    basis = json.loads(lease.with_suffix(".rmeta.semio-deps").read_text())
    identities = {stem.rsplit("-", 1)[0]: stem for stem, _ in basis["dependencies"]}
    serde, = release.glob(f"*/*/out/lib{identities['serde_json']}.rmeta")
    available = {path.stem.removeprefix("lib"): path.parent
                 for path in release.glob("*/*/out/*.rmeta")}
    deps = json.loads(serde.with_suffix(".rmeta.semio-deps").read_text())["dependencies"]
    includes = {serde.parent, *(available[name] for name, _ in deps if name in available)}

    source = (ROOT / "🔁️reinstall/🦀️.rs").read_text(encoding="utf-8")
    flight = (ROOT / "🔁️reinstall/✈️flight/🦀️.rs").read_text(encoding="utf-8")
    def token(path):
        return json.dumps(str(path), ensure_ascii=False)

    shared = part(source, 'fn number(', '/// 🏁')
    decision = part(source, '/// 🛤', '/// 🔧 Starts the background flight')
    record = part(flight, '/// 🧾 What the last install', '/// 🧾 The record of the last install')
    marker = source.index('let (now, interval) = (vector["routeCases"]')
    start = source.rfind('    #[test]', 0, marker)
    end = source.index('    #[test]', marker)
    golden = source[start:end].replace('include_str!("../🧪️tests/🔁️reinstall/🔣️.json")',
                                       "include_str!(" + token(VECTORS) + ")")

    wrapper = f"""
use serde_json::Value;
use std::path::PathBuf;
use std::sync::LazyLock;
static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!({token(POLICY)})).unwrap());
{shared}
mod flight {{ {record} }}
{decision}
#[cfg(test)]
mod tests {{
    use super::*;
    fn record(snapshot: &str, ok: bool, at_ms: u64) -> flight::Record {{
        flight::Record {{ snapshot: snapshot.into(), ok, at_ms, output: String::new() }}
    }}
    {golden}
    #[test]
    fn early_returns_and_an_unavailable_capture_do_not_start() {{
        assert_eq!(route(false, None, false, None, || panic!("opt-out consumed source"), 1), Route::Off);
        let moved = PathBuf::from("new-repo");
        assert_eq!(route(true, Some(moved.clone()), true, None, || panic!("handoff consumed source"), 1), Route::Handoff(moved));
        assert_eq!(route(true, None, false, None, || None, 1), Route::Off);
    }}
}}
"""
    with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated", prefix="rfp-") as directory:
        target = Path(directory)
        probe, binary = target / "probe.rs", target / "probe"
        probe.write_text(wrapper, encoding="utf-8")
        env = {**os.environ,"SDKROOT":str(sdk),"TMPDIR":directory,"SEMIO_REPO_SELF_REINSTALL":"off"}
        cmd = ["repo","capacity","run","--memory=768","--jobs=1","--language=en","--",
               compiler,"--edition=2021","--test",probe,"-o",binary,
               "-Zunstable-options","-Clinker-flavor=darwin-lld",f"-Clinker={linker}",f"-Lnative={sdk / 'usr/lib'}"]
        cmd += [f"-Ldependency={path}" for path in sorted(includes)]
        cmd += [f"--extern=serde_json={path}" for path in (serde, serde.with_suffix(".rlib"))]
        subprocess.run(cmd, check=True, env=env)
        subprocess.run([binary, "--nocapture"], check=True, env=env)


if __name__ == "__main__":
    model()
    if len(sys.argv) > 1:
        native()
