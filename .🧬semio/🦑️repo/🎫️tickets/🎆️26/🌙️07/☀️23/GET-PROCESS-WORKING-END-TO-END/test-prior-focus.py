"""🧪 Exercise both prior-focus receipt validations without launching a browser."""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess

ticket = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("prior", ticket / "validate-prior-focus.py")
prior = importlib.util.module_from_spec(spec)
spec.loader.exec_module(prior)
prior.generated = ticket / "🗑️generated/prior-focus-mock"
prior.generated.mkdir(parents=True, exist_ok=True)
process = "a" * 64 + " " + "b" * 64
robotic = "c" * 64 + " " + "d" * 64
source = json.loads((ticket / "process-actions-world.json").read_text())
world = source[:3] + [row for row in source[3:] if row["name"].startswith(("X0 ", "F", "H", "K", "D"))]
world_bytes = json.dumps(world, ensure_ascii=False, indent=2).encode()
world_path = prior.generated / "world.json"
world_path.write_bytes(world_bytes + b"\n")
archive = ticket / "process-actions-historyedit.json"
history = json.loads(archive.read_text())
assert len(history) == 32 and len(world) == 31


def create(kind):
    tag = "mock-" + kind
    steps = history if kind == "historyedit" else world
    raw = archive.read_bytes().rstrip(b"\n") if kind == "historyedit" else world_bytes
    scenario = "process-actions-historyedit.json" if kind == "historyedit" else str(world_path.relative_to(ticket))
    report = {"consoleErrors": [], "stepResults": [{"name": row["name"]} for row in steps], "run": {"tag": tag, "scenario": scenario, "scenarioSha256": hashlib.sha256(raw).hexdigest(), "passed": True, "expectedSteps": len(steps), "ranSteps": len(steps), "failures": [], "hubReceipt": {"wasmSha256": "a" * 64, "provenanceSha256": "b" * 64}, "roboticReceipt": {"wasmSha256": "c" * 64, "provenanceSha256": "d" * 64}}}
    (prior.generated / f"{tag}.done").write_text("0\n")
    return tag, report


def write(tag, report):
    (prior.generated / f"{tag}-report.json").write_text(json.dumps(report))


for kind in ("historyedit", "world"):
    tag, report = create(kind)
    write(tag, report)
    first = prior.validate(tag, kind, process, robotic)
    assert len(first) == 64
    changed = copy.deepcopy(report)
    changed["extra"] = "changed after validation"
    write(tag, changed)
    assert prior.validate(tag, kind, process, robotic) != first
    write(tag, report)
    mutations = [lambda x: x["run"].update(tag="wrong"), lambda x: x["run"].update(scenarioSha256="0" * 64), lambda x: x["run"].update(scenario="wrong"), lambda x: x["run"].update(passed=False), lambda x: x["run"].update(ranSteps=0), lambda x: x["run"]["hubReceipt"].update(wasmSha256="0" * 64), lambda x: x["run"]["roboticReceipt"].update(provenanceSha256="0" * 64), lambda x: x["consoleErrors"].append("error"), lambda x: x["stepResults"].pop()]
    for mutate in mutations:
        invalid = copy.deepcopy(report)
        mutate(invalid)
        write(tag, invalid)
        try:
            prior.validate(tag, kind, process, robotic)
            raise AssertionError(f"accepted invalid {kind} report")
        except (ValueError, OSError):
            pass
    write(tag, report)
    (prior.generated / f"{tag}.done").write_text("1\n")
    try:
        prior.validate(tag, kind, process, robotic)
        raise AssertionError("accepted failed status")
    except ValueError:
        pass
    try:
        prior.validate("../bad", kind, process, robotic)
        raise AssertionError("accepted unsafe tag")
    except ValueError:
        pass
    if kind == "world":
        (prior.generated / f"{tag}.done").write_text("0\n")
        world_path.write_bytes(b"[]\n")
        try:
            prior.validate(tag, kind, process, robotic)
            raise AssertionError("accepted modified world source")
        except ValueError:
            pass
        world_path.write_bytes(world_bytes + b"\n")
shell = ticket / "run-published-process-acceptance.sh"
subprocess.run(["/bin/zsh", "-n", str(shell)], check=True)
text = shell.read_text()
assert text.index("phase=prior-focus") < text.index("phase=preview\nif ! curl")
assert text.index('== "$prior_world_hash"') < text.index("phase=browser\n")
assert text.index('== "$prior_historyedit_hash"') < text.index("phase=browser\n")
assert 'V="$V" ACC_ONLY=browser ./acceptance.sh' in text
print("prior world and archive positive/negative bindings, scenario hashes, terminal status, and shell syntax passed")
