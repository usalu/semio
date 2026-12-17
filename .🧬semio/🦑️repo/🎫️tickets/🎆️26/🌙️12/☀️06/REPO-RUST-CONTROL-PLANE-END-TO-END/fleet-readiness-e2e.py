"""Verify the native fleet blocker command on a temporary registered store."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time


def main():
    binary = Path(sys.argv[1]).resolve(strict=True)
    owner = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready")
    fixture = json.loads((owner / "🧪️cases.json").read_text(encoding="utf-8"))
    parent = Path(__file__).parent / "🗑️generated"
    parent.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=parent, prefix="readiness-") as directory:
        root = Path(directory).resolve()
        (root / "📋️project.json").write_text("{}", encoding="utf-8")
        (root / "package.json").write_text('{"workspaces":[]}', encoding="utf-8")
        store = root / "store"
        worker = store / "v1" / "origins" / "g1-m03"
        worker.mkdir(parents=True)
        (worker / "fleet-auth.json").write_text("{}", encoding="utf-8")
        env = dict(os.environ, SEMIO_STORE_ROOT=str(store), SEMIO_REPO_PROFILE="1")
        for name in ("SEMIO_FLEET_STORE_ROOT", "SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT", "SEMIO_MACHINE_STATE_DIRECTORY",
                     "SEMIO_BUILD_GRAPH_POLICY", "SEMIO_BUILD_TOOL", "SEMIO_BUILD_WORKERS", "SEMIO_LANGUAGE",
                     "LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"):
            env.pop(name, None)

        def run(worker_name, code, environment):
            result = subprocess.run(
                [str(binary), f"--repo={root}", "fleet", "why-not-ready", worker_name, "--json", "--language=en"],
                env=environment,
                capture_output=True,
                encoding="utf-8",
                timeout=15,
            )
            assert result.returncode == code, (result.returncode, result.stdout, result.stderr)
            assert "door.runtime" not in result.stderr and "spawn.bun" not in result.stderr, result.stderr
            return json.loads(result.stdout)

        before = time.time_ns() // 1_000_000
        blocked = run("m03", 1, env)
        observation = blocked["workers"][0]["observation"]
        assert before <= observation["atMs"] <= time.time_ns() // 1_000_000, observation
        assert {**observation, "atMs": 1} == fixture["reports"]["blocked"]["workers"][0]["observation"]
        observation["atMs"] = 1
        assert blocked == fixture["reports"]["blocked"]
        assert run("m99", 2, env) == fixture["reports"]["unknown"]
        for language in ("en", "de", None):
            args = [str(binary), f"--repo={root}", "fleet", "why-not-ready", "m03"]
            if language:
                args.append(f"--language={language}")
            result = subprocess.run(args, env=env, capture_output=True, encoding="utf-8", timeout=15)
            assert result.returncode == 1, (result.returncode, result.stdout, result.stderr)
            assert "door.runtime" not in result.stderr and "spawn.bun" not in result.stderr, result.stderr
            selected = ("en", "de") if language is None else (language,)
            expected = [fixture["reports"]["blocked"]["workers"][0][choice] for choice in selected]
            assert result.stdout.splitlines() == expected, result.stdout
        status = worker / "ready.json"
        status.write_text(json.dumps({"ready": True, "updatedMs": (time.time_ns() // 1_000_000) - 700_000}), encoding="utf-8")
        (worker / "head.json").write_text("{}", encoding="utf-8")
        stale = run("g1-m03", 1, env)["workers"][0]
        assert stale["kind"] == "unverified-record" and stale["observation"]["freshness"] == "stale", stale
        status.write_text(json.dumps({"ready": True, "updatedMs": time.time_ns() // 1_000_000}), encoding="utf-8")
        assert run("g1-m03", 0, env)["workers"][0]["kind"] == "ready"
        machine = root / ".cache" / "f" / "machine.json"
        machine.parent.mkdir(parents=True, exist_ok=True)
        invalid_store = root / "unregistered-store"
        machine.write_text(json.dumps({"originId": "g1-m03", "groupId": "invalid group", "storeRoot": str(invalid_store)}), encoding="utf-8")
        assert run("g1-m03", 0, env)["workers"][0]["kind"] == "ready"
        machine.write_text(json.dumps({"originId": "g1-m03", "groupId": "g1", "storeRoot": str(store)}), encoding="utf-8")
        env["SEMIO_STORE_ROOT"] = str(invalid_store)
        assert run("g1-m03", 0, env)["workers"][0]["kind"] == "ready"
        machine.unlink()
        env.pop("SEMIO_STORE_ROOT")
        assert run("m03", 2, env)["error"] == "no-store"
    print("Native fleet readiness passed its isolated CLI checks.")


if __name__ == "__main__":
    main()
