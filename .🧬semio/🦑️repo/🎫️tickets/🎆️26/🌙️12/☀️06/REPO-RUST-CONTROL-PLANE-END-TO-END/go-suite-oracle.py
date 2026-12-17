"""🐹 Resolve the neutral suite with the registered standard Go package loader."""
from pathlib import Path
import json
import os
import subprocess
import tempfile

ticket = Path(__file__).parent
fixture_path = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🐹️go-plan/🧪️tests/🪆️suite/🔣️.json")
fixture = json.loads(fixture_path.read_text())
expected = fixture["expected"]
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)

def documents(output):
    decoder = json.JSONDecoder()
    offset = 0
    while offset < len(output):
        start = output.find("\n{", offset)
        if start < 0:
            return
        value, end = decoder.raw_decode(output, start + 1)
        yield value
        offset = end

with tempfile.TemporaryDirectory(prefix="suite-go-list-", dir=generated) as work:
    scratch = Path(work).resolve()
    root = scratch / "source"
    temporary = scratch / "tmp"
    temporary.mkdir()
    for relative, content in fixture["files"].items():
        input_ = root / relative
        assert input_.is_relative_to(root) and all(part not in (".", "..") for part in Path(relative).parts)
        input_.parent.mkdir(parents=True, exist_ok=True)
        input_.write_text(content, encoding="utf-8")
    module = root / fixture["module"]
    overlay = scratch / "overlay.json"
    projected = dict(expected["sourceReplacements"] + expected["testReplacements"])
    overlay.write_text(json.dumps({"Replace": {str(root / target): str(root / source) for target, source in projected.items()}}))
    collision = fixture["checks"]["discardedDependencyTest"]
    assert collision["target"] in fixture["files"] and collision["target"] not in projected
    env = {**os.environ, "GOWORK": "off", "GOTOOLCHAIN": "local", "GOFLAGS": "", "GOTELEMETRY": "off",
           "GOPROXY": "off", "GOSUMDB": "off", "GOTMPDIR": str(temporary), "TMPDIR": str(temporary),
           "TMP": str(temporary), "TEMP": str(temporary)}
    for directory, selects, source_rows, test_rows in (
        (module, expected["packages"], [row for row in expected["sourceReplacements"] if row[0].startswith(fixture["module"] + "/")],
         expected["testReplacements"]),
        (root / "replacement dep", ["."], [row for row in expected["sourceReplacements"] if row[0].startswith("replacement dep/")], []),
    ):
        command = ["repo", "tools", "exec", "--light", "go", "--", "-C", str(directory), "list",
                   "-json", "-mod=readonly", "-overlay=" + str(overlay), *selects]
        checked = subprocess.run(command, env=env, text=True, capture_output=True, timeout=90)
        if checked.returncode:
            raise SystemExit(checked.stderr + checked.stdout)
        packages, sources, tests, authored = [], [], [], []
        for facts in documents("\n" + checked.stdout):
            physical = Path(facts["Dir"])
            relative = physical.relative_to(directory).as_posix()
            packages.append("." if relative == "." else "./" + relative)
            located = lambda paths: [(physical / path).relative_to(root).as_posix() for path in paths]
            sources.extend(path for path in located(facts.get("GoFiles", [])) if path in projected)
            for path in located(facts.get("TestGoFiles", []) + facts.get("XTestGoFiles", [])):
                if path in projected:
                    tests.append(path)
                else:
                    authored.append(path)
        assert sorted(packages) == selects, packages
        assert sorted(sources) == sorted(path for path, _ in source_rows), sources
        assert sorted(tests) == sorted(path for path, _ in test_rows), tests
        if directory == root / collision["module"]:
            assert collision["target"] in authored, authored
            print("Go recognized the discarded collision target as an authored test file.")
        print(f"Go package loader verified {len(packages)} package selectors, {len(sources)} source overlays and {len(tests)} test overlays.")
