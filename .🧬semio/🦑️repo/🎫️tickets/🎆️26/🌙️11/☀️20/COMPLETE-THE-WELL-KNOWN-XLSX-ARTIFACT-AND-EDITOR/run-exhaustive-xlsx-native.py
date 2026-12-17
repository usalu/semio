import json
import os
from pathlib import Path
import shutil
import subprocess
import sys


def main():
    """🧪️ Runs the repository-generated XLSX case plans through the native host."""
    ticket = Path(__file__).resolve().parent
    workspace = next(p for p in ticket.parents if (p / "🧰️framework").is_dir())
    generated = ticket / "🗑️generated"
    work = generated / "native-cases"
    work.mkdir(parents=True, exist_ok=True)
    env = os.environ | {
        "CARGO_TARGET_DIR": str(generated / "cargo"),
        "CARGO_BUILD_JOBS": "1",
        "CARGO_INCREMENTAL": "0",
        "RUSTC": "rustc",
        "RUSTC_WRAPPER": "",
        "SEMIO_TEST_ARTIFACT_DIR": str(work),
    }
    source = Path(sys.argv[1]).resolve()
    results = {}
    failed = False
    for role in ("oracle", "subject"):
        original, = source.glob(f"work/*-{role}-rust/📋️plan.json")
        plan = json.loads(original.read_text())
        if plan["case"] != "🔀️mutate-xlsx-ecma-376" or plan["level"] != "exhaustive" or plan["role"] != role:
            raise ValueError(f"{original} is not the selected XLSX exhaustive plan")
        area = work / role
        area.mkdir(exist_ok=True)
        for part in ("Cargo.toml", "src/main.rs"):
            target = area / part
            target.parent.mkdir(exist_ok=True)
            shutil.copyfile(source / "hosts" / original.parent.name / part, target)
        plan_file = area / "plan.json"
        out = area / "results.jsonl"
        plan.update(workDir=str(area / "work"), resultsPath=str(out), outputDir=str(area), artifactDir=str(area / "artifacts"))
        plan_file.write_text(json.dumps(plan, ensure_ascii=False))
        out.unlink(missing_ok=True)
        features = ["--features", "sut"] if role == "subject" else []
        with (area / "host.log").open("w") as stream:
            status = subprocess.run(
                ["cargo", "run", "--offline", "--quiet", "--manifest-path", str(area / "Cargo.toml"),
                 *features, "--", "--plan", str(plan_file), "--out", str(out)],
                cwd=workspace, env=env, stdout=stream, stderr=subprocess.STDOUT,
            ).returncode
        if not out.is_file():
            print(f"{role} failed before exercising scenarios, exit {status}", flush=True)
            continue
        records = {record["scenario"]: record for record in map(json.loads, out.read_text().splitlines())}
        results[role] = records
        failed |= len(records) != len(plan["scenarios"])
        print(f"{role} ran {len(records)} of {len(plan['scenarios'])} scenarios", flush=True)
        for scenario, record in records.items():
            if record["status"] != "passed":
                failed = True
                print(f"{role} {scenario} {record['status']} {record['diagnostics']}", flush=True)
    if len(results) != 2:
        return 1
    oracle, subject = results["oracle"], results["subject"]
    matched = 0
    for scenario in sorted(oracle.keys() | subject.keys()):
        reference = oracle.get(scenario, {})
        actual = subject.get(scenario, {})
        if reference.get("status") != "passed" or actual.get("status") != "passed":
            failed = True
            continue
        if reference["output"]["projection"] == actual["output"]["projection"]:
            matched += 1
        else:
            failed = True
            print(f"{scenario} projections differ", flush=True)
    print(f"{matched} scenarios matched exactly", flush=True)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
