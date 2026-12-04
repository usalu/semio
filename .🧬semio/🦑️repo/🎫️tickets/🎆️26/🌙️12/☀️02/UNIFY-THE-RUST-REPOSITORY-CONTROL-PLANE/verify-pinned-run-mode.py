"""🎚️ Compare the native selected-manifest observation with independent JSON and filesystem facts."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile

binary, checkout, scratch = map(Path, sys.argv[1:4])
law = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📋️project/🔣️.json")
with tempfile.TemporaryDirectory(prefix="rm-", dir=scratch) as staged:
    root = Path(staged)
    owner = root / "src"
    owner.mkdir()
    registry = root / "📋️build-owners.json"
    manifest = owner / "📋️project.json"
    declaration = {"defaultConfiguration": "release", "metadata": {"semio": {"buildMode": {"fixed": "prototype", "modes": ["prototype", "release"]}}}}
    document = {"name": "a", "targets": {"build": declaration}}
    registry.write_text(json.dumps({"version": 1, "owners": [{"name": "a", "root": "src", "manifest": "src/📋️project.json", "packages": []}], "catalogProviders": []}, ensure_ascii=False))
    manifest.write_text(json.dumps(document, ensure_ascii=False))
    policy = root / law
    policy.parent.mkdir(parents=True)
    policy.write_bytes((checkout / law).read_bytes())
    original = json.loads(manifest.read_text())["targets"]["build"]
    expected = f'{original["metadata"]["semio"]["buildMode"]["fixed"]} {original["defaultConfiguration"]}\n'
    arguments = [binary, root, "a", "build"]
    for change in (None, "cancel", manifest, registry, "unrelated-description", policy):
        with subprocess.Popen(arguments, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as actor:
            actual=actor.stdout.readline()
            assert actual == expected, (change,actual,expected,actor.poll())
            if change == "unrelated-description" or isinstance(change, Path):
                destination = policy if change == "unrelated-description" else change
                replacement = destination.with_name("new")
                if destination == policy:
                    schema=json.loads(policy.read_bytes())
                    if change == "unrelated-description":
                        schema["description"]="Independent project schema edit"
                    else:
                        schema["$defs"]["BuildModeDeclaration"]["additionalProperties"]=True
                    replacement.write_text(json.dumps(schema, ensure_ascii=False))
                else:
                    replacement.write_bytes(change.read_bytes() + b"\n")
                os.replace(replacement, destination)
            actor.stdin.write("cancel\n" if change == "cancel" else "check\n")
            actor.stdin.flush()
            assert actor.stdout.readline() == ("true\n" if change in (None, "unrelated-description") else "false\n")
            assert actor.wait(timeout=5) == 0
        if change == policy:
            policy.write_bytes((checkout / law).read_bytes())

    document["targets"]["build"]["metadata"]["semio"]["buildMode"]["unknown"] = "release"
    manifest.write_text(json.dumps(document))
    assert subprocess.run(arguments, capture_output=True, timeout=5).returncode == 75
    manifest.write_text(json.dumps({"name": "another", "targets": {}}))
    assert subprocess.run(arguments, capture_output=True, timeout=5).returncode == 75
    manifest.unlink()
    manifest.symlink_to(policy)
    assert subprocess.run(arguments, capture_output=True, timeout=5).returncode == 75
    print(json.dumps({"physicalModeObservations": 9, "selectedOwner": "a", "selectedTarget": "build"}))
