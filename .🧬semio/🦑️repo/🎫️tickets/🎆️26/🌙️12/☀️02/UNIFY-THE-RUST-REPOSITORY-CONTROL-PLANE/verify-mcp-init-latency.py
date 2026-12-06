"""⏲️ Measure the actual native MCP dry-run process and check the public latency report."""
import argparse
import hashlib
import json
from pathlib import Path
import os
import statistics
import subprocess
import tempfile
import time

PHASE = "mcp.workspace.initialize"


def warm_processes(binary, root, env):
    samples = []
    for _ in range(10):
        started = time.monotonic_ns()
        with subprocess.Popen([binary, "mcp", "codex", "--dry-run"], cwd=root, env=env,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
            try:
                assert child.wait(timeout=10) == 0
                wall = (time.monotonic_ns() - started) / 1e6
                assert child.stdout.read() == b""
                rows = [json.loads(line) for line in child.stderr.read().splitlines() if line.startswith(b"{")]
            finally:
                if child.poll() is None:
                    child.kill()
                    child.wait()
        durations = [phase["duration"] for process in rows if process.get("version") == 1 and process.get("unit") == "ms"
                     for phase in process["rows"] if phase["phase"] == PHASE]
        assert len(durations) == 1 and 0 < durations[0] <= wall, durations
        samples.append({"wallMs": wall, "phaseMs": durations[0]})
    samples = samples[1:]
    return {"samples": samples, "wallMedianMs": statistics.median(sample["wallMs"] for sample in samples),
            "phaseMedianMs": statistics.median(sample["phaseMs"] for sample in samples)}


def verify_benchmark(binary, root, env):
    def run(arguments, local_env):
        return subprocess.run([binary, "bench", "latency", "--commands=mcp-init", *arguments], cwd=root,
                              env=local_env, input=b"", capture_output=True, timeout=35)

    completed = run(["--runs=5", "--json", "--strict"], env)
    report = json.loads(completed.stdout)
    assert completed.returncode == 0, (completed.returncode, report, completed.stderr.decode())
    result, = report["results"]
    assert result["command"] == "mcp-init" and result["mode"] == "dry-run" and result["status"] == "ran"
    assert len(result["samples"]) == 5
    assert all(sample["exit"] == 0 and sample["observation"]["profilePhase"]["name"] == PHASE
               and sample["observation"]["profilePhase"]["durationMs"] > 0 for sample in result["samples"])
    assert {row["metric"] for row in result["verdict"]["rows"]} == {"wall", "phase:mcp"}
    assert result["verdict"]["status"] == "ok"
    translations = {}
    for language, phrase in {"en": "MCP workspace initialization (dry run)", "de": "MCP-Arbeitsbereichsinitialisierung (Probelauf)"}.items():
        translated = run(["--runs=1", f"--lang={language}"], env)
        assert translated.returncode == 0 and phrase in translated.stdout.decode(), translated.stdout
        translations[language] = translated.stdout.decode()
    generated = Path(__file__).resolve().parent / "🗑️generated"
    with tempfile.TemporaryDirectory(dir=generated, prefix="mcp-profile-failure-") as name:
        child = Path(name) / "absent-phase"
        child.write_text("#!/bin/sh\nprintf '%s\\n' mcp.workspace.initialize >&2\nexit 0\n")
        child.chmod(0o700)
        rejected = run(["--runs=2", "--json", "--strict"], dict(env, SEMIO_REPO_BINARY=str(child)))
        negative, = json.loads(rejected.stdout)["results"]
        assert rejected.returncode == 1 and negative["status"] == "failed" and negative["verdict"] is None
        assert negative["samples"][0]["exit"] == 0 and negative["samples"][0]["observation"]["profilePhase"]["durationMs"] is None
        assert f"Missing required profile phase {PHASE}" in negative["reason"]
    return {"native": report, "translations": translations, "missingProfile": negative}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    parser.add_argument("sha256")
    parser.add_argument("root", type=Path)
    parser.add_argument("--bench", action="store_true")
    options = parser.parse_args()
    binary = options.binary.resolve(strict=True)
    with binary.open("rb") as stream:
        assert hashlib.file_digest(stream, "sha256").hexdigest() == options.sha256
    root = options.root.resolve(strict=True)
    env = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_")}
    env.update(SEMIO_LANGUAGE="en", SEMIO_REPO_PROFILE="json")
    output = dict(binary=options.sha256, root=str(root), baseline=warm_processes(binary, root, env))
    if options.bench:
        output.update(verify_benchmark(binary, root, env))
    print(json.dumps(output, ensure_ascii=False))


if __name__ == "__main__":
    main()
