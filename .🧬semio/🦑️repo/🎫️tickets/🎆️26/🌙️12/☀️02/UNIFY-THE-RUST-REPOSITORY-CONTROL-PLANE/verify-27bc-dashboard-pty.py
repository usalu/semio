"""🎛️ Verify the published 27bc source through standalone, headless PTY journeys."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
from qualification_source import hold_qualification_source

TICKET = Path(__file__).resolve().parent
REPO = next(path for path in TICKET.parents if (path / "rust-toolchain.toml").is_file())
GENERATED = TICKET / "🗑️generated"
ROUTES = GENERATED / "routes"
SEAL = "27bcdbdecd9fc8d574b77bc1ab1196c512abde7b6df8d32c07a75d9f30d057f5"
SOURCE = REPO / ".cache/s" / SEAL[:12]
DASHBOARD = SOURCE / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard"
SUITE = DASHBOARD / "🧪️tests/🧭️journeys"
MANIFEST = SUITE / "📦️packages/🦀️rust"
ACCEPTED = GENERATED / "accepted/58408191efb48a1d-9b8b54f995bec28a"
BUN = Path.home() / "Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
DEPENDENCIES = ROUTES / "dashboard-66c-load-driver.json"
STANDALONE = ROUTES / (SEAL[:12] + "-standalone-dashboard.json")
CASES = (
    "a_person_can_preview_a_file_through_the_actual_native_repo_gate",
    "an_agent_test_is_visible_read_only_after_dashboard_reattachment",
    "the_fleet_shows_live_detail_and_store_loss_in_both_languages",
    "fleet_detail_tracks_readiness_failures_and_live_stage_outcomes",
    "a_person_can_launch_monitor_and_cancel_one_fleet_test_from_the_keyboard",
    "a_cancelled_task_replays_its_exact_terminal_receipt_after_reattaching",
)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def write(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def selected_inputs(rows):
    wanted = {p.relative_to(SOURCE).as_posix() for p in SUITE.rglob("*.rs")}
    wanted |= {p.relative_to(SOURCE).as_posix() for p in (DASHBOARD / "🧪️tests/🧫️fixtures").rglob("*") if p.is_file()}
    wanted.add((DASHBOARD / "🚪️entrypoint/🦀️.rs").relative_to(SOURCE).as_posix())
    materials = {}
    for row in rows.read_text(encoding="utf-8").splitlines():
        kind, name, *fields = row.split("\t")
        if name in wanted:
            assert kind == "f" and digest(SOURCE / name) == fields[0], row
            materials[name] = fields[0]
    assert materials.keys() == wanted
    return materials


def actions(environment, compiler, standalone, release, material):
    libraries = json.loads(DEPENDENCIES.read_bytes())["deps"]
    command = [compiler, "--test", "--edition=2024", "-A", "dead_code", "--crate-name", "dashboard_27bc_actions"]
    directories = set()
    for name, row in libraries.items():
        library = REPO / row["path"]
        assert digest(library) == row["sha256"]
        directories.add(library.parent)
        command += ["--extern", f"{name}={library}"]
    for directory in sorted(directories):
        command += ["-L", f"dependency={directory}"]
    trials = []
    with tempfile.TemporaryDirectory(prefix="dt-", dir=GENERATED) as directory:
        stage = Path(directory)
        driver = stage / "driver"
        subprocess.run([*command, SUITE / "🦀️.rs", "-o", driver], cwd=SOURCE, env=environment, check=True)
        driver_sha = digest(driver)
        for index, name in enumerate(CASES):
            artifacts = stage / str(index)
            artifacts.mkdir()
            started = time.monotonic()
            result = subprocess.run([driver, "--exact", name, "--nocapture", "--test-threads=1"],
                                    cwd=SOURCE, env={**environment, "SEMIO_TEST_ARTIFACT_DIR": str(artifacts)},
                                    capture_output=True, text=True, timeout=110)
            logfile = ROUTES / f"27bc-dashboard-action-{index}.log"
            logfile.write_text(result.stdout + result.stderr, encoding="utf-8")
            timings = [line for line in result.stderr.splitlines() if line.startswith(("en ", "de "))]
            trials.append({"name": name, "exit": result.returncode, "seconds": time.monotonic()-started,
                           "timings": timings, "log": str(logfile)})
            assert digest(driver) == driver_sha
            print(name, result.returncode, *timings, sep="\n", flush=True)
            write(ROUTES / "27bc-dashboard-actions.json", {"source": SEAL, "repo": release["binary"]["sha256"],
                  "standalone": standalone["sha256"], "driver": driver_sha, "materials": material, "runs": trials})
    return all(row["exit"] == 0 for row in trials)


def main():
    modes = sys.argv[1:]
    assert modes and set(modes) <= {"actions", "preferences", "fleet"}
    hold_qualification_source(REPO, SEAL)
    rows = SOURCE / ".snapshot.rows"
    assert digest(rows) == SEAL
    release_receipt = ACCEPTED / "release-source.json"
    release = json.loads(release_receipt.read_bytes())
    standalone = json.loads(STANDALONE.read_bytes())
    binary = ACCEPTED / "repo"
    semio = Path(standalone["binary"])
    assert release["source"] == standalone["sourceDigest"] == SEAL
    assert digest(binary) == release["binary"]["sha256"]
    assert digest(semio) == standalone["sha256"]
    compiler = Path(standalone["compiler"])
    environment = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_")}
    environment.update(CARGO_MANIFEST_DIR=str(MANIFEST), SEMIO_TEST_CLI=str(semio), SEMIO_TOOL_REPO=str(binary),
                       SEMIO_TEST_TIME_SCALE="1", PATH=os.pathsep.join([str(BUN.parent), environment["PATH"]]))
    results = []
    for mode in modes:
        if mode == "actions":
            material = selected_inputs(rows)
            results.append(actions(environment, compiler, standalone, release, material))
            assert digest(rows) == SEAL and selected_inputs(rows) == material
            assert digest(binary) == release["binary"]["sha256"] and digest(semio) == standalone["sha256"]
        else:
            result = subprocess.run([sys.executable, TICKET / "verify-dashboard-release-latency.py",
                                     "--source", SOURCE, "--source-sha", SEAL, "--repo", binary,
                                     "--release-receipt", release_receipt, "--dashboard-receipt", STANDALONE,
                                     "--driver-deps", DEPENDENCIES, "--compiler", compiler, "--bun", BUN,
                                     "--receipt", ROUTES / f"27bc-dashboard-{mode}-latency.json",
                                     "--repetitions", "5", "--scenario", mode], env=environment, cwd=REPO)
            results.append(result.returncode == 0)
    return 0 if all(results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
