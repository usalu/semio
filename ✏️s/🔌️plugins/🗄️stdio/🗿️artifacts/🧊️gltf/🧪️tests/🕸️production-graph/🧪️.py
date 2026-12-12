import json
import os
import subprocess
from pathlib import Path

root = next(p for p in Path(__file__).resolve().parents if (p / "🌎️hub/Cargo.toml").is_file())
gltf = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf"
fixture = json.loads(Path(__file__).with_name("🔣️.json").read_text())
env = dict(os.environ, RUSTC_BOOTSTRAP="1")

def cargo(cwd, *args):
    return json.loads(subprocess.check_output(["cargo", *args], cwd=cwd, env=env))

def package_id(unit):
    return unit["pkg_id"].split("#")[-1].split("@")[0]

graph = cargo(root / "🌎️hub", "build", "--locked", "--unit-graph", "-Z", "unstable-options", "--target", fixture["target"], "-p", fixture["component"])
packages = {package_id(unit) for unit in graph["units"]}
assert fixture["productionPackage"] in packages
assert fixture["testPackage"] not in packages
metadata = cargo(gltf, "metadata", "--locked", "--no-deps", "--format-version", "1")
test = next(p for p in metadata["packages"] if p["name"] == fixture["testPackage"])
assert test["id"] in metadata["workspace_members"]
assert any(t["name"] == fixture["testTarget"] and "lib" in t["kind"] for t in test["targets"])
print("Production graph excludes projection tests; standalone workspace target remains available.")
