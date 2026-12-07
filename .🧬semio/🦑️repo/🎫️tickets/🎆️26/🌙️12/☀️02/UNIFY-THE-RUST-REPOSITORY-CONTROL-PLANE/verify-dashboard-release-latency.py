"""⌨️ Repeat the maintained bilingual PTY load journey against frozen subjects."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import re
import statistics
import subprocess
import tempfile
import time

TICKET = Path(__file__).resolve().parent
WORKSPACE = next(parent for parent in TICKET.parents if (parent / "rust-toolchain.toml").is_file())
GENERATED = TICKET / "🗑️generated"
DASHBOARD = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard")
SUITE = DASHBOARD / "🧪️tests/🧭️journeys"
MANIFEST = SUITE / "📦️packages/🦀️rust"
FIXTURES = DASHBOARD / "🧪️tests/🧫️fixtures/🧭️journeys"
JOURNEYS = {
    "fleet": "navigation_and_launch_stay_responsive_beside_a_large_retained_fleet",
    "preferences": "cold_preference_journals_keep_the_first_frame_cancellable",
}

def read_json(path):
    return json.loads(path.read_bytes())

def digest(path):
    hasher = hashlib.sha256()
    with Path(path).open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            hasher.update(chunk)
    return hasher.hexdigest()

def verified(path, sha256):
    actual = digest(path)
    if actual != sha256:
        raise ValueError(f"{path}: expected {sha256}, found {actual}")
    return actual

def fixture_inputs(rows_path, source, paths):
    wanted = {path.relative_to(source).as_posix() for path in paths}
    rows = {}
    with rows_path.open(encoding="utf-8") as lines:
        for line in lines:
            kind, name, *fields = line.rstrip("\n").split("\t")
            if name in wanted:
                if kind != "f" or len(fields) != 2 or name in rows:
                    raise ValueError(f"Expected one sealed file for {name}")
                rows[name] = verified(source / name, fields[0])
    if rows.keys() != wanted:
        raise ValueError(f"Missing sealed fixture rows {wanted - rows.keys()}")
    return rows

def parser(vectors, rows):
    units = vectors["durationUnitsToMilliseconds"]
    duration = "(?P<value>[0-9]+(?:[.][0-9]+)?)(?P<unit>" + "|".join(units) + ")"
    rules = []
    for template, fields in rows.items():
        pattern = re.escape(template)
        for field in fields:
            token = duration.replace("<value>", f"<{field}>").replace("<unit>", f"<{field}Unit>")
            pattern = pattern.replace(re.escape("{" + field + "}"), token)
        rules.append((re.compile(r"(?P<locale>en|de) " + pattern), fields))

    def parse(line):
        for regex, fields in rules:
            if match := regex.fullmatch(line):
                return match["locale"], {field: float(match[field]) * units[match[field + "Unit"]] for field in fields}
        return None

    return parse

def summarize(samples):
    return {
        "n": len(samples),
        "p50": statistics.median(samples),
        "p95": sorted(samples)[math.ceil(len(samples) * 0.95) - 1],
        "max": max(samples),
    }

def verify_workspace_cleanup(stage, dashboard, env):
    fixtures = list(stage.glob("j*"))
    for fixture in fixtures:
        workspace, runtime = fixture / "w", fixture / "r"
        if workspace.is_dir() and runtime.is_dir():
            local = dict(env, SEMIO_DASHBOARD_RUNTIME_DIR=str(runtime), SEMIO_DASHBOARD_INSTANCE="")
            subprocess.run([str(dashboard), "daemon", "stop"], cwd=workspace, env=local,
                           timeout=10, capture_output=True, check=True)
    if fixtures:
        raise ValueError(f"Private journey workspaces remained after exit: {[path.name for path in fixtures]}")

def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--source", type=Path, required=True)
    cli.add_argument("--source-sha", required=True)
    cli.add_argument("--repo", type=Path, required=True)
    cli.add_argument("--release-receipt", type=Path, required=True)
    cli.add_argument("--dashboard-receipt", type=Path, required=True)
    cli.add_argument("--driver-deps", type=Path, required=True)
    cli.add_argument("--compiler", type=Path, required=True)
    cli.add_argument("--bun", type=Path, required=True)
    cli.add_argument("--receipt", type=Path, required=True)
    cli.add_argument("--repetitions", type=int)
    cli.add_argument("--scenario", choices=JOURNEYS, default="fleet")
    cli.add_argument("--compare-development", action="store_true")
    args = cli.parse_args()
    vectors_file = TICKET / "dashboard-release-latency-vectors.json"
    vectors = read_json(vectors_file)
    check_parse = parser(vectors, vectors["timingRows"])
    for example in vectors["parseExamples"]:
        actual = check_parse(example["input"])[1]
        expected = example["milliseconds"]
        assert actual.keys() == expected.keys()
        assert all(math.isclose(actual[key], expected[key], rel_tol=1e-12) for key in expected)
    fleet = args.scenario == "fleet"
    rows = vectors["timingRows" if fleet else "preferencesTimingRows"]
    parse = parser(vectors, rows)
    journey = JOURNEYS[args.scenario]
    required = {field for fields in rows.values() for field in fields}
    repetitions = vectors["repetitions"] if args.repetitions is None else args.repetitions
    if repetitions < 1:
        cli.error("--repetitions must be positive")
    source = args.source.resolve()
    rows_path = source / ".snapshot.rows"
    verified(rows_path, args.source_sha)
    release = read_json(args.release_receipt)
    dashboard = read_json(args.dashboard_receipt)
    if isinstance(release["source"], dict):
        release_source = release["cut"]
        dashboard_source = dashboard["cut"]
        shared_source = (release_source == dashboard_source == args.source_sha and
                         release["source"] == dashboard["source"] and
                         release["source"]["sourceDigest"] == release_source and
                         Path(release["root"]) == Path(dashboard["root"]) == source)
        if not shared_source or dashboard["purpose"] != "sealed-dashboard-local-qualification":
            raise ValueError("Private release subjects do not match the fixture Source")
        dashboard_bin = Path(dashboard["binary"])
        repo_digest = release["sha256"]
        profile = "release"
    else:
        release_source = release["source"]
        dashboard_source = dashboard["source"]
        shared_source = release_source.startswith(dashboard_source)
        dashboard_bin = Path(dashboard["executable"])
        repo_digest = release["binary"]["sha256"]
        profile = dashboard["profile"]
    if not shared_source and not (args.compare_development and profile == "dev" and dashboard.get("materials")):
        raise ValueError("Repo and dashboard receipts differ in Source")
    audited = {
        args.repo: repo_digest,
        dashboard_bin: dashboard["sha256"],
        args.compiler: digest(args.compiler),
        args.bun: digest(args.bun),
        args.release_receipt: digest(args.release_receipt),
        args.dashboard_receipt: digest(args.dashboard_receipt),
        args.driver_deps: digest(args.driver_deps),
        vectors_file: digest(vectors_file),
        Path(__file__): digest(__file__),
    }
    if not shared_source:
        audited.update({WORKSPACE / name: sha256 for name, sha256 in dashboard["materials"].items()})
    compiler = [str(args.compiler), "--edition=2024", "--test", "--crate-name", "dashboard_load", "-A", "dead_code"]
    libraries = read_json(args.driver_deps)["deps"]
    for name, row in libraries.items():
        library = WORKSPACE / row["path"]
        audited[library] = row["sha256"]
        compiler.extend(["--extern", f"{name}={library}"])
    compiler.extend(["-L", "dependency=" + str(library.parent)])
    for path, sha256 in audited.items():
        verified(path, sha256)
    driver_sources = [source / SUITE / part / "🦀️.rs" for part in ["🏋️load", "🧰️steps", "🖥️terminal", "🏗️workspace"]]
    fixtures = [source / FIXTURES / path for path in ("🔣️.json", "🏗️workspace/📜️script.ts", "🏗️workspace/🟦️.ts", "🏗️workspace/📋️project.json", "../🎮️registry/🏗️workspace.json")]
    fixtures[-1] = fixtures[-1].resolve()
    fixture_and_driver_inputs = [
        *driver_sources, *fixtures,
        source / DASHBOARD / "📊️fleet/🧪️tests/🧫️fixtures/observation.json",
        source / SUITE / "🏋️load/🚀️launch/🔣️.json",
    ]
    materials = fixture_inputs(rows_path, source, fixture_and_driver_inputs)
    fixture = read_json(fixtures[0])
    keyboard_limit = fixture["fleetNavigation"]["maximumInteractionMilliseconds"]
    if fixture["fleetNavigation"]["origins"] != 384 or fixture["retainedSessions"]["count"] != 128:
        raise ValueError("Maintained workload changed; update timing vectors")
    if fixture["coldPreferences"]["eventsPerJournal"] != 16000:
        raise ValueError("Maintained preferences workload changed; update timing vectors")
    cases = []
    receipt = {
        "version": 1, "platform": os.uname().sysname if hasattr(os, "uname") else os.name,
        "workload": journey, "fixtureSource": args.source_sha, "releaseSource": release_source,
        "dashboardProfile": profile, "dashboardRoster": dashboard.get("rosterSha256"),
        "dashboardSource": dashboard_source, "sharedReleaseSource": shared_source,
        "inputs": {str(path): sha256 for path, sha256 in audited.items()},
        "sourceFiles": materials, "keyboardLimitMs": keyboard_limit if fleet else None,
        "lockedProgressLimitMs": fixture["coldPreferences"]["lockFrameMilliseconds"] if not fleet else None,
        "runs": cases,
    }
    env = dict(os.environ, CARGO_MANIFEST_DIR=str(source / MANIFEST), SEMIO_TEST_CLI=str(dashboard_bin),
               SEMIO_TOOL_REPO=str(args.repo), SEMIO_TEST_TIME_SCALE="1",
               PATH=os.pathsep.join([str(args.repo.parent), str(args.bun.parent), os.environ["PATH"]]))
    for key in ("SEMIO_RUN_DIRECTORY", "SEMIO_RUN_ID", "SEMIO_KEEP_WORKSPACES", "SEMIO_PTY_FLEET_BASELINE", "SEMIO_PTY_TASK_CURSOR_CPU",
                "SEMIO_PTY_PREFERENCES_BASELINE", "SEMIO_PTY_PREFERENCES_MEASURE"):
        env.pop(key, None)
    launch_check = subprocess.run([str(args.repo), "--lang=en", "--version"], cwd=source, env=env,
                                  text=True, capture_output=True, timeout=15, check=True)
    receipt["repoVersion"] = launch_check.stdout.strip()
    with tempfile.TemporaryDirectory(prefix="dl-", dir=GENERATED) as directory:
        stage = Path(directory)
        driver = stage / ("driver.exe" if os.name == "nt" else "driver")
        subprocess.run(compiler + [str(driver_sources[0]), "-o", str(driver)], env=env, check=True)
        receipt["driverSha256"] = digest(driver)
        env["SEMIO_TEST_ARTIFACT_DIR"] = str(stage)
        for sample in range(repetitions):
            started = time.monotonic()
            load_average = list(os.getloadavg()) if hasattr(os, "getloadavg") else None
            try:
                result = subprocess.run([str(driver), "--exact", journey, "--nocapture", "--test-threads=1"],
                                        cwd=source, env=env, text=True, capture_output=True, timeout=90)
            finally:
                verify_workspace_cleanup(stage, dashboard_bin, env)
            print(result.stdout + result.stderr, flush=True)
            timings = {locale: {} for locale in vectors["locales"]}
            for line in result.stderr.splitlines():
                if parsed := parse(line):
                    locale, values = parsed
                    if timings[locale].keys() & values.keys():
                        raise ValueError("Duplicate timing row")
                    timings[locale].update(values)
            cases.append({"sample": sample + 1, "seconds": time.monotonic() - started, "exit": result.returncode, "loadAverage": load_average, "ms": timings})
            receipt["sourceStable"] = materials == fixture_inputs(rows_path, source, fixture_and_driver_inputs)
            args.receipt.write_text(json.dumps(receipt, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
            if not receipt["sourceStable"]:
                raise ValueError("Sealed fixture input set changed during execution")
            if not result.returncode and any(row.keys() != required for row in timings.values()):
                raise ValueError("Every successful run must time all protocol frames in both locales")
            if fleet and any(row[k] > keyboard_limit for row in timings.values() for k in vectors["keyboard"] if k in row):
                raise ValueError("An input exceeded the maintained absolute keyboard budget")
        verified(driver, receipt["driverSha256"])
    receipt["summaryMs"] = {}
    for locale in vectors["locales"]:
        receipt["summaryMs"][locale] = {}
        for metric in sorted(required):
            readings = [case["ms"][locale][metric] for case in cases if metric in case["ms"][locale]]
            if readings:
                receipt["summaryMs"][locale][metric] = summarize(readings)
    receipt["failedSamples"] = [sample["sample"] for sample in cases if sample["exit"]]
    verified(rows_path, args.source_sha)
    for path, sha256 in audited.items():
        verified(path, sha256)
    receipt["verifiedAfter"] = True
    args.receipt.write_text(json.dumps(receipt, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    if receipt["failedSamples"]:
        raise SystemExit(1)

if __name__ == "__main__":
    main()
