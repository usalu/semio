"""🚪 Verify native dashboard ownership and the public CLI and MCP handoff to a real standalone."""
from hashlib import file_digest
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
sys.dont_write_bytecode = True
from qualification_source import hold_qualification_source

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
checkout = Path.cwd()
mac = json.loads((routes / "706d83b4acab-dashboard-local-subject.json").read_bytes())
repo = json.loads((routes / "706d83b4acab-macos-private-subject.json").read_bytes())
assert mac["source"] == repo["source"]
source = Path(mac["root"])
cut = mac["cut"]
hold_qualification_source(checkout, cut)
audit_only = sys.argv[1:] == ["--audit-only"]
assert not sys.argv[1:] or audit_only
if not audit_only:
    plan = json.loads(os.environ["SEMIO_HOST_CAPACITY_PLAN"])
    assert os.environ["SEMIO_HOST_CAPACITY_GRANT"] == plan["id"]


def digest(path):
    """🔏️ Witness the physical installed, sealed, and compiler input bytes."""
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


rows = source / ".snapshot.rows"
assert digest(rows) == cut
seal = {name: fields[0] for kind, name, *fields in
        (line.split("\t") for line in rows.read_text().splitlines()) if kind == "f"}
product, = source.glob("🧰*/🛍*/🦑*/🔨*")
cli = product / "⌨️cli"
dashboard = product / "🎛️dashboard"
entry = cli / "🚪️entrypoint/🦀️.rs"
standalone = dashboard / "🚪️entrypoint/🦀️.rs"
cli_fixture = cli / "🧫️fixtures/🚪️entrypoint/🔣️.json"
suite = dashboard / "🧪️tests/🧭️journeys"
manifest = suite / "📦️packages/🦀️rust"
fixtures = dashboard / "🧪️tests/🧫️fixtures/🧭️journeys"
registry = product / "🚀️launcher/🗂️registry/🔣️.json"
policy = product / "📚️library/🏗️build/🔬️test-file"
policies = [registry, source / json.loads(registry.read_bytes())["language"]["protocol"],
            source / "🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🧬️schema/🔣️.json",
            *(policy / name for name in ("🔣️.json", "🧬️schema/🔣️.json", "📖️texts/🔣️.json")),
            *(source / row["table"] for row in json.loads((policy / "🔣️.json").read_bytes())["tables"])]
materials = {path: seal[path.relative_to(source).as_posix()]
             for path in [entry, standalone, cli_fixture, manifest / "Cargo.toml",
                          dashboard / "🦀️.rs", dashboard / "🧱️invocation-catalog/🦀️.rs",
                          cli / "🧭️repo-cli/🚪️entrypoint/🔌️mcp/🦀️.rs", *policies,
                          *suite.rglob("*.rs"), *(p for p in fixtures.rglob("*") if p.is_file())]}
assert '("dashboard", _) => semio_framework_repo_dashboard::run_selected(&plan.arguments, root.as_deref())' in entry.read_text()
assert "semio_framework_repo_dashboard::run(&" in standalone.read_text()
prefixes = json.loads(cli_fixture.read_bytes())["dashboardChildExecutables"]
assert all(row["prefix"] == (["dashboard"] if Path(row["executable"]).stem.lower() == "repo" else []) for row in prefixes)
native = Path(repo["binary"])
dash = Path(mac["binary"])
installed = Path(shutil.which("repo")).resolve()
installation = installed.with_name("release-source.json")
active = json.loads(installation.read_bytes())
compiler = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
bun = Path.home() / "Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
deps = routes / "dashboard-66c-load-driver.json"
materials.update({rows: cut, native: repo["sha256"], dash: mac["sha256"], installed: active["binary"]["sha256"],
                  compiler: "939289c7771f14193a29e272e2198014e55417ea0b9f3836a1c1faa09b7fde06",
                  bun: "35d20dd0263e5c950194434b925454fdfa9ba6e4467da960410fa05b08a7a5b5",
                  **{p: digest(p) for p in (installation, deps, Path(__file__))}})
arguments = []
for name, row in json.loads(deps.read_bytes())["deps"].items():
    library = checkout / row["path"]
    materials[library] = row["sha256"]
    arguments += ["--extern", f"{name}={library}"]
assert all(digest(path) == expected for path, expected in materials.items())
symbols = {}
for name, binary in (("sealedRepo", native), ("sealedStandalone", dash), ("installedRepo", installed)):
    raw = subprocess.check_output(["/usr/bin/nm", binary], text=True, timeout=30)
    target, = (line.rsplit(None, 1)[-1] for line in raw.splitlines()
               if line.endswith("_30semio_framework_repo_dashboard12run_selected"))
    main, = (line.rsplit(None, 1)[-1] for line in raw.splitlines()
             if line.endswith(("_4repo4main", "_5semio4main")))
    with subprocess.Popen(["/usr/bin/otool", "-tvV", "-p", main, binary], stdout=subprocess.PIPE, text=True) as inspect:
        instructions = []
        seen = False
        for line in inspect.stdout:
            if line.strip() == f"{main}:":
                seen = True
            elif seen and line.rstrip().endswith(":"):
                break
            elif seen:
                instructions.append(line.strip())
                assert len(instructions) <= 4096
        inspect.stdout.close()
        inspect.wait(timeout=10)
    if name == "sealedStandalone":
        call = next(line for line in instructions if "\tbl\t" in line and "semio_framework_repo_dashboard3run" in line)
    else:
        call = next(line for line in instructions if "\tbl\t" in line and line.endswith(target))
    symbols[name] = {"main": main, "dashboardEntry": target, "branch": call}
assert all(digest(path) == expected for path, expected in materials.items())
audit = {"fixtureSource": cut, "installedSource": active["source"], "childPrefixes": prefixes,
         "symbols": symbols, "inputs": {str(path): expected for path, expected in materials.items()}}
if audit_only:
    (routes / "706d-dashboard-entry-macos-branches.json").write_text(json.dumps(audit, ensure_ascii=False, indent=2))
    print(json.dumps(symbols, ensure_ascii=False))
    raise SystemExit(0)
env = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_")}
env.update(CARGO_MANIFEST_DIR=str(manifest), SEMIO_TEST_CLI=str(dash), SEMIO_TEST_TIME_SCALE="1",
           PATH=os.pathsep.join([str(bun.parent), env["PATH"]]))
cases = ("a_person_can_preview_a_file_through_the_actual_native_repo_gate",
         "an_agent_test_is_visible_read_only_after_dashboard_reattachment")
attempts = {}
with TemporaryDirectory(prefix="di-", dir=generated) as directory:
    stage = Path(directory)
    driver = stage / "driver"
    subprocess.run([compiler, "--test", "--edition=2024", "-A", "dead_code", "--crate-name", "dashboard_entry",
                    *arguments, "-L", f"dependency={library.parent}", suite / "🦀️.rs", "-o", driver], env=env, check=True)
    driver_sha = digest(driver)
    for kind, binary in (("sealed", native), ("installed", installed)):
        env["SEMIO_TOOL_REPO"] = str(binary)
        for index, case in enumerate(cases):
            artifacts = stage / f"{kind[0]}{index}"
            artifacts.mkdir()
            env["SEMIO_TEST_ARTIFACT_DIR"] = str(artifacts)
            result = subprocess.run([driver, "--exact", case, "--nocapture", "--test-threads=1"],
                                    cwd=source, env=env, text=True, capture_output=True, timeout=140)
            log = routes / f"706d-dashboard-entry-{kind}-{index}.log"
            log.write_text(result.stdout + result.stderr)
            print(kind, case, result.returncode, result.stdout + result.stderr, flush=True)
            lines = re.findall(r"^(en|de) (?:native Test File preview|agent test request).+$",
                               result.stdout + result.stderr, re.MULTILINE)
            attempts[f"{kind}:{case}"] = {"exit": result.returncode, "log": str(log),
                                         "locales": lines, "binary": str(binary), "sha256": materials[binary]}
            if result.returncode == 0:
                assert set(lines) == {"en", "de"} and "1 passed; 0 failed" in result.stdout
            assert digest(driver) == driver_sha
assert all(digest(path) == expected for path, expected in materials.items())
assert Path(shutil.which("repo", path=os.environ["PATH"])).resolve() == installed
record = {**audit, "standalone": mac["sha256"], "driverSha256": driver_sha, "attempts": attempts}
(routes / "706d-dashboard-entry-result.json").write_text(json.dumps(record, ensure_ascii=False, indent=2))
assert all(row["exit"] == 0 for key, row in attempts.items() if key.startswith("sealed:"))
