"""🧪 Exercise native tool preparation with a real installed Node child."""
import argparse
import copy
import json
from pathlib import Path
import os
import shutil
import subprocess
import tempfile


def contents(source, original, case):
    edit = case.get("edit")
    if edit == "original":
        return source
    if edit == "duplicate":
        return source.replace(case["needle"].encode("utf-8"), case["replacement"].encode("utf-8"), 1)
    document = copy.deepcopy(original)
    if "pointer" in case:
        value = next(row for row in document["tools"] if row["id"] == case["tool"]) if "tool" in case else document
        *elements, final = case["pointer"].split("/")[1:]
        for element in elements:
            value = value[int(element) if isinstance(value, list) else element]
        key = int(final) if isinstance(value, list) else final
        if edit == "reverse":
            value[key].reverse()
        else:
            value[key] = case["value"]
    return json.dumps(document, ensure_ascii=False, separators=(",", ":")).encode("utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("repo", type=Path, help="focused native preparation executable")
    parser.add_argument("--node", type=Path, required=True)
    parser.add_argument("--runtime-cache", type=Path, required=True)
    args = parser.parse_args()
    ticket = Path(__file__).resolve().parent
    checkout = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
    generated = ticket / "🗑️generated"
    product = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
    launcher = product / "🚀️launcher/🗂️registry/🔣️.json"
    tools = Path("🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json")
    source = (checkout / tools).read_bytes()
    original = json.loads(source)
    launcher_document = json.loads((checkout / launcher).read_bytes())
    fixture_path = product / "⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🧪️tests/registry-authority.json"
    cases = json.loads((checkout / fixture_path).read_bytes())
    env = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_") and key != "REPO_ROOT"}
    env.update(SEMIO_TOOL_NODE=str(args.node.absolute()), SEMIO_RUNTIME_CACHE=str(args.runtime_cache.absolute()), NODE_OPTIONS="--no-warnings")
    native = args.repo.absolute()
    program = 'console.log(JSON.stringify({args:process.argv.slice(1),cwd:process.cwd(),locale:process.env.SEMIO_LANGUAGE,tool:process.env.SEMIO_TOOL_RUN,filtered:!process.env.NODE_OPTIONS}));process.exitCode=19;'
    tail = ["-e", program, "", "space arg", "ü"]
    failures = []
    with tempfile.TemporaryDirectory(dir=generated, prefix="tx-") as temporary:
        private = Path(temporary)
        caller = private / "caller"
        caller.mkdir()
        selected = private / "Répo tool"
        selected.mkdir()
        (selected / "package.json").write_text('{"workspaces":[]}', encoding="utf-8")
        (selected / "📋️project.json").write_text("{}", encoding="utf-8")
        for path in (launcher, Path(launcher_document["language"]["protocol"])):
            target = selected / path
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(checkout / path, target)
        registry = selected / tools
        registry.parent.mkdir(parents=True, exist_ok=True)
        oracle_env = dict(env, SEMIO_LANGUAGE="de", SEMIO_TOOL_RUN="node")
        oracle_env.pop("NODE_OPTIONS")
        oracle = subprocess.run([args.node.absolute(), *tail], cwd=caller, env=oracle_env, capture_output=True, timeout=15)
        assert oracle.returncode == 19 and json.loads(oracle.stdout)["filtered"] and not oracle.stderr, oracle
        for case in cases:
            registry.write_bytes(contents(source, original, case))
            result = subprocess.run([native, "--repo", "../" + selected.name, "--lang=de", "tools", "exec", "--light", "node", "--", *tail],
                                    cwd=caller, env=env, capture_output=True, timeout=15)
            correct = ((result.returncode, result.stdout, result.stderr) == (oracle.returncode, oracle.stdout, oracle.stderr)
                       if case["allow"] else result.returncode == 75 and not result.stdout and not result.stderr)
            print(f"{'PASS' if correct else 'FAIL'} {case['id']}: exit={result.returncode}")
            if not correct:
                failures.append(case["id"])
                if result.stderr:
                    print(result.stderr.decode("utf-8", errors="replace"))
    print(f"{len(failures)} of {len(cases)} checks failed for {native}")
    return bool(failures)


if __name__ == "__main__":
    raise SystemExit(main())
