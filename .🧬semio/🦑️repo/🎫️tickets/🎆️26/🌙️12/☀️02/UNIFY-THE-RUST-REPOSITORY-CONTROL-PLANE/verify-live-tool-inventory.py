"""🔎 Verify public tool inventory against the explicitly selected checkout."""
import argparse
import copy
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def inventory_rows(stdout):
    try:
        inventory = json.loads(stdout)
    except ValueError:
        return []
    if not isinstance(inventory, list):
        return []
    return [row for row in inventory if isinstance(row, dict) and {"id", "kind", "summary"} <= row.keys()]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("repo", type=Path, help="public repo executable or stable installed dispatcher")
    parser.add_argument("--source", type=Path, help="authoritative checkout or captured Source for inventory fixtures")
    args = parser.parse_args()
    binary = args.repo.absolute()
    ticket = Path(__file__).resolve().parent
    checkout = args.source if args.source else next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
    generated = ticket / "🗑️generated"
    generated.mkdir(exist_ok=True)
    launcher = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json")
    tools = Path("🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json")
    launcher_document = json.loads((checkout / launcher).read_bytes())
    original_bytes = (checkout / tools).read_bytes()
    original = json.loads(original_bytes)
    changed = copy.deepcopy(original)
    repo = next(row for row in changed["tools"] if row["id"] == "repo")
    original_summary = repo["summary"].copy()
    for language in original_summary:
        repo["summary"][language] += f" [private inventory witness {language}]"
    expected = repo["summary"].copy()
    invalid = copy.deepcopy(changed)
    next(row for row in invalid["tools"] if row["id"] == "repo")["summary"]["en"] = 42
    def json_bytes(value):
        return json.dumps(value, ensure_ascii=False).encode("utf-8")

    extended = copy.deepcopy(changed)
    extra = {**copy.deepcopy(repo), "id": "fixture-tool", "commands": ["fixture-tool"]}
    extended["tools"] = [extra, *reversed(extended["tools"])]
    collision = copy.deepcopy(extended)
    collision["tools"][0]["commands"] = [repo["commands"][0]]
    valid = {"baseline": original, "changed": changed, "extended": extended}
    states = {
        "baseline": original_bytes,
        "changed": json_bytes(changed),
        "extended": json_bytes(extended),
        "ambiguous-command": json_bytes(collision),
        "duplicate-json-key": b'{"tools":[],' + json_bytes(original)[1:],
        "wrong-type": json_bytes(invalid),
        "malformed": b'{"tools": [',
        "missing": None,
    }
    env = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_") and key != "REPO_ROOT"}
    checks = 0
    failures = []
    with tempfile.TemporaryDirectory(dir=generated, prefix="ti-") as temporary:
        work = Path(temporary)
        caller = work / "caller"
        caller.mkdir()
        selected = work / "Répo test"
        selected.mkdir()
        (selected / "package.json").write_text('{"workspaces":[]}', encoding="utf-8")
        (selected / "📋️project.json").write_text("{}", encoding="utf-8")
        for path in (launcher, Path(launcher_document["language"]["protocol"]), tools.parent / original["$schema"]):
            target = selected / path
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(checkout / path, target)
        registry = selected / tools
        for state, data in states.items():
            if data is None:
                registry.unlink()
            else:
                registry.write_bytes(data)
            for language in ("en", "de"):
                for presentation in ("json", "text"):
                    selector = ["--repo", "../" + selected.name] if language == "en" else ["--repo=../" + selected.name]
                    command = [str(binary), *selector, "--lang=" + language, "tools", "list"]
                    if presentation == "json":
                        command.append("--json")
                    result = subprocess.run(command, cwd=caller, env=env, capture_output=True, timeout=15)
                    stdout = result.stdout.decode("utf-8", errors="replace")
                    stderr = result.stderr.decode("utf-8", errors="replace")
                    rows = inventory_rows(stdout)
                    repo_rows = [entry for entry in rows if entry["id"] == "repo"]
                    summary = repo_rows[0]["summary"] if len(repo_rows) == 1 else None
                    heading = original["messages"]["listHeader"][language]
                    text_inventory = any(line.strip() == heading for line in stdout.splitlines())
                    has_inventory = bool(rows or text_inventory)
                    status = "original" if summary == original_summary else "changed" if summary == expected else "inventory" if has_inventory else "no inventory"
                    if state in valid:
                        declared = [entry["id"] for entry in valid[state]["tools"]]
                        if presentation == "json":
                            observed = [entry["id"] for entry in rows]
                            correct = observed == declared and summary == (original_summary if state == "baseline" else expected)
                        else:
                            lines = stdout.splitlines()
                            observed = [line.split()[0] for line in lines[1:] if line.strip()]
                            correct = bool(lines) and lines[0] == heading and observed == declared
                        correct = result.returncode == 0 and correct
                    else:
                        correct = result.returncode > 0 and not stdout.strip()
                    checks += 1
                    label = f"{state} {language} {presentation}"
                    print(f"{'PASS' if correct else 'FAIL'} {label}: exit={result.returncode} observation={status}")
                    if not correct:
                        failures.append(label)
                        if stderr:
                            print(stderr.splitlines()[0])
    print(f"{len(failures)} of {checks} checks failed for {binary}")
    return bool(failures)


if __name__ == "__main__":
    raise SystemExit(main())
