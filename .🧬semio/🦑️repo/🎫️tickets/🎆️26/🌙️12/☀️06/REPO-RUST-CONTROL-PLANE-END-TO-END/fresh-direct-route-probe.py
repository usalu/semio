"""🧪 Verify the exact fresh-direct routing source and shared task argument parser."""
from pathlib import Path
import json
import os
import re
import sqlite3
import subprocess
import sys
import tempfile

modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules").resolve()
cli = modules / "⌨️cli"
source = cli / "🧭️repo-cli/🏃️script-runtime/fresh_direct.rs"
fixture = cli / "🧪️tests/🧫️fixtures/🚪️entrypoint/fresh-direct-plan.json"
pinned = modules / "📚️library/🏗️build/🗂️queries/pinned_inputs.rs"
shared = pinned.read_text().split("pub(crate) fn plan_words", 1)[1].split("\npub(crate) fn serve_plan", 1)[0]
lane = Path(sys.argv[1]).resolve()
graph = next((lane / "semio-framework-repo-library-build-graph").glob("*/out/*.rlib"))
rustc = ["repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc"]
metadata = subprocess.run(rustc + ["-Zls=root", str(graph.with_suffix(".rmeta"))], capture_output=True, text=True, check=True)
serde_id = re.search(r"^\d+ serde_json-([a-f0-9]+) hash ", metadata.stdout + "\n" + metadata.stderr, re.MULTILINE).group(1)
serde = next((lane / "serde_json").glob(f"*/out/libserde_json-{serde_id}.rlib"))

def flags(crate, archive):
    return [f"--extern={crate}={artifact}" for artifact in (archive, archive.with_suffix(".rmeta"))]

oracle = """
WITH rows AS (
  SELECT value FROM json_each(?1,'$.cases')
), facts AS (
  SELECT value,
    (SELECT count(*) FROM json_each(rows.value,'$.flags') WHERE value IN ('--dry-run','--dry-run=true','--dry-run=false')) AS dry_count,
    (SELECT count(*) FROM json_each(rows.value,'$.flags') WHERE value IN ('--dry-run','--dry-run=true')) AS dry_true,
    (SELECT count(*) FROM json_each(rows.value,'$.flags') WHERE value IN ('--exclude-dependencies','--exclude-task-dependencies=true')) AS direct_true,
    EXISTS(SELECT 1 FROM json_each(rows.value,'$.flags') WHERE value = '--' OR value LIKE '--graph%') AS extra
  FROM rows
)
SELECT json_extract(value,'$.name'), CASE
  WHEN json_extract(value,'$.policy') IS NOT 'fresh' OR json_extract(value,'$.tool') IS NOT 'semio'
    OR json_type(value,'$.env') IS NOT NULL OR dry_count <> 1 OR dry_true <> 1 OR direct_true <> 1 OR extra
      THEN 'fallback'
  WHEN json_extract(value,'$.source') IN ('signal','cancelled') THEN 'cancelled'
  WHEN json_extract(value,'$.source') = 'ok' THEN 'served'
  ELSE 'fallback' END
FROM facts
"""
raw = fixture.read_text()
with sqlite3.connect(":memory:") as database:
    expected = [(row["name"], row["verdict"]) for row in json.loads(raw)["cases"]]
    assert database.execute(oracle, (raw,)).fetchall() == expected
print(f"SQLite reproduced all {len(expected)} route verdicts.", flush=True)

test = r"""
#[test]
fn actual_task_parser_admits_the_public_smoke_and_preserves_its_tool_and_policy() {
    let owner = "@leutwiler/realparts-of-powers-z-n:build:release";
    let args = ["run", owner, "--tool=semio", "--graph-policy=fresh", "--dry-run", "--exclude-dependencies"]
        .map(str::to_owned);
    let env = |_: &str| None;
    let normalized = fresh_direct::words(&args, &env, || plan_words(&args, &env)).unwrap();
    assert_eq!(normalized, ["run", owner, "--dry-run", "--exclude-dependencies"]);
    let parsed = fresh_direct::attempt(&normalized, None, &|| false, |plan| {
        assert_eq!(plan.admission["kind"], "tasks");
        assert_eq!(plan.admission["tasks"][0]["configuration"], "release");
        Ok("plan".into())
    });
    assert_eq!(parsed, Ok(Some("plan".into())));
    let offload = |key: &str| (key == "SEMIO_OFFLOAD").then(|| "1".into());
    assert!(fresh_direct::words(&args, &offload, || plan_words(&args, &offload)).is_none());
    let mut duplicates = args.to_vec();
    duplicates.push("--graph-policy=fresh".into());
    assert!(fresh_direct::words(&duplicates, &env, || plan_words(&duplicates, &env)).is_none());
}
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(prefix="fresh-route-", dir=generated) as work:
        scratch = Path(work)
        harness = scratch / "lib.rs"
        harness.write_text(f'#[path = "{source.as_posix()}"]\nmod fresh_direct;\n'
            + "mod version { pub type Environment<'a> = &'a dyn Fn(&str) -> Option<String>; }\n"
            + "pub(crate) fn plan_words" + shared + test, encoding="utf-8")
        exe = scratch / ("probe.exe" if os.name == "nt" else "probe")
        response = scratch / "rustc-args"
        arguments = ["--test", "--edition=2021", "--crate-name=fresh_direct_route_probe", "-o", str(exe), str(harness),
            *flags("semio_framework_repo_library_build_graph", graph), *flags("serde_json", serde),
            *("-Ldependency=" + str(path) for path in sorted(lane.glob("*/*/out")) if path.is_dir())]
        response.write_text("\n".join(arguments) + "\n", encoding="utf-8")
        env = {**os.environ, "TMPDIR": str(scratch.resolve()), "TMP": str(scratch.resolve()), "TEMP": str(scratch.resolve())}
        subprocess.run(rustc + ["@" + str(response)], check=True, env=env)
        raise SystemExit(subprocess.run(["repo", "capacity", "run", "--memory=64", "--", str(exe)], check=False, env=env).returncode)
finally:
    try:
        generated.rmdir()
    except OSError:
        pass
