"""🧪 Rerun the same retained Fleet PTY workload on two standalone executables."""
import argparse
import json
import os
from pathlib import Path
import runpy
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
qualification = runpy.run_path(str(ticket / "verify-dashboard-release-latency.py"))
root, generated = qualification["WORKSPACE"], qualification["GENERATED"]
fleet_journey = qualification["JOURNEYS"]["fleet"]
read, digest, verified = (qualification[name] for name in ("read_json", "digest", "verified"))
old = read(generated / "routes/dashboard-session-page-final-fleet.json")
stack = {Path(path): sha for path, sha in old["inputs"].items()}
vectors = read(ticket / "dashboard-release-latency-vectors.json")
parse = qualification["parser"](vectors, vectors["timingRows"])

def subjects(name):
    return next(path for path in stack if path.name == name)

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--repetitions", type=int, default=3)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    original = subjects("semio")
    baseline = original if args.baseline is None else args.baseline.resolve(strict=True)
    candidate = args.candidate.resolve(strict=True)
    repo, bun, compiler = (subjects(name) for name in ("repo", "bun", "rustc"))
    dep_map = read(subjects("dashboard-66c-load-driver.json"))["deps"]
    inputs = {root / path: sha for path, sha in old["sourceFiles"].items()}
    inputs.update({path: stack[path] for path in (repo, bun, compiler)})
    inputs[baseline] = stack[original] if baseline == original else digest(baseline)
    inputs[candidate] = digest(candidate)
    compile_args = [str(compiler), "--edition=2024", "--test", "--crate-name", "dashboard_load", "-A", "dead_code"]
    for name, row in dep_map.items():
        library = root / row["path"]
        inputs[library] = row["sha256"]
        compile_args.extend(["--extern", f"{name}={library}"])
    compile_args.extend(["-L", "dependency=" + str(library.parent)])
    for path, sha in inputs.items():
        verified(path, sha)
    suite = root / qualification["SUITE"]
    records = []
    with tempfile.TemporaryDirectory(prefix="dr-", dir=generated) as directory:
        stage = Path(directory)
        driver = stage / "driver"
        environment = dict(os.environ, CARGO_MANIFEST_DIR=str(root / qualification["MANIFEST"]),
                           SEMIO_TOOL_REPO=str(repo), SEMIO_TEST_TIME_SCALE="1", SEMIO_TEST_ARTIFACT_DIR=str(stage),
                           PATH=os.pathsep.join((str(repo.parent), str(bun.parent), os.environ["PATH"])))
        for key in ("SEMIO_RUN_DIRECTORY", "SEMIO_RUN_ID", "SEMIO_KEEP_WORKSPACES", "SEMIO_PTY_FLEET_BASELINE", "SEMIO_PTY_TASK_CURSOR_CPU"):
            environment.pop(key, None)
        subprocess.run(compile_args + [str(suite / "🏋️load/🦀️.rs"), "-o", str(driver)], env=environment, check=True)
        driver_sha = digest(driver)
        for index in range(args.repetitions):
            pair = (baseline, candidate) if index % 2 == 0 else (candidate, baseline)
            for binary in pair:
                env = dict(environment, SEMIO_TEST_CLI=str(binary))
                run = subprocess.run([driver, "--exact", fleet_journey, "--nocapture", "--test-threads=1"],
                                     cwd=root, env=env, text=True, capture_output=True, timeout=90)
                qualification["verify_workspace_cleanup"](stage, binary, env)
                assert run.returncode == 0, (index, binary, run.stdout, run.stderr)
                locales = {locale: {} for locale in vectors["locales"]}
                for line in run.stderr.splitlines():
                    if parsed := parse(line):
                        locale, timings = parsed
                        locales[locale].update(timings)
                assert all(row.keys() == {field for fields in vectors["timingRows"].values() for field in fields} for row in locales.values())
                records.append({"sample": index + 1, "binary": str(binary), "load": os.getloadavg(), "ms": locales})
    for path, sha in inputs.items():
        verified(path, sha)
    result = {"driver": driver_sha, "verifiedInputs": {str(path): sha for path, sha in inputs.items()}, "samples": records}
    args.output.write_text(json.dumps(result, indent=2) + "\n")
    for binary in (baseline, candidate):
        group = [record["ms"] for record in records if record["binary"] == str(binary)]
        print(json.dumps({"sha256": inputs[binary], "ms": {locale: [row[locale] for row in group] for locale in vectors["locales"]}}))

if __name__ == "__main__":
    main()
