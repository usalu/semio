"""🪢 Stage the guarded native Canvas maintenance module against its exact parent."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import json
import os
import tomllib

root = Path.cwd().resolve()
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
parent = generated / "wgpu-mounted-canvas-candidate-source-dec13.zip"
expected = "10a4581fc59a51f7db0ba679bba2a61cfe5d9f6c21d0ec0ed18e75b5f4516e56"
assert sha256(parent.read_bytes()).hexdigest() == expected
base = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎨️scene-canvas2d")
root_path = (base / "🦀️.rs").as_posix()
manifest_path = (base / "📦️packages/🦀️rust/Cargo.toml").as_posix()
module_path = (base / "🪢️native-raster/🦀️.rs").as_posix()
async_inputs = {
 "🧰️framework/🔨️modules/⏳️async/🔔️worker-parking/🦀️.rs": generated / "worker-parking-wake-dec13.rs",
 "🧰️framework/🔨️modules/⏳️async/🔔️maintenance/🦀️.rs": generated / "worker-maintenance-try-dec13.rs",
 "🧰️framework/🔨️modules/⏳️async/🖥️native-pool/🦀️.rs": generated / "worker-native-maintenance-try-dec13.rs",
 "🧰️framework/🔨️modules/🧵️job/⏱️context/⏸️park/🦀️.rs": generated / "original-owned-sync-input-peer-parse.rs",
}
with ZipFile(parent) as source:
 stage = json.loads(source.read("stage.json"))
 tree = {name[5:]: source.read(name) for name in source.namelist() if name.startswith("tree/") and not name.endswith("/")}
 for path,data in tree.items():
  assert stage["outputs"][path] == sha256(data).hexdigest(), path
 old_root = tree[root_path].decode()
 insertion = "\n#[cfg(all(not(target_arch = \"wasm32\"), not(target_os = \"wasi\")))]\n#[path = \"🪢️native-raster/🦀️.rs\"]\npub mod native_raster;\n"
 assert "mod native_raster;" not in old_root
 tree[root_path] = (old_root + insertion).encode()
 cargo = tree[manifest_path].decode()
 anchor = '[target.\'cfg(not(target_arch = "wasm32"))\'.dependencies]\n'
 assert cargo.count(anchor) == 1
 package_root = root / Path(manifest_path).parent
 park = root / "🧰️framework/🔨️modules/🧵️job/⏱️context/⏸️park/📦️packages/🦀️rust"
 binary = root / "🧰️framework/🔨️modules/🚪️io/🔢️binary/📥️source/📦️packages/🦀️rust"
 deps = (f'semio-framework-job-park = {{ path = "{os.path.relpath(park, package_root)}" }}\n'
         f'semio-framework-io-binary-source = {{ path = "{os.path.relpath(binary, package_root)}" }}\n')
 cargo = cargo.replace(anchor, anchor + deps, 1)
 manifest = tomllib.loads(cargo)
 native_deps = manifest["target"]['cfg(not(target_arch = "wasm32"))']["dependencies"]
 assert (package_root / native_deps["semio-framework-job-park"]["path"] / "Cargo.toml").is_file()
 assert (package_root / native_deps["semio-framework-io-binary-source"]["path"] / "Cargo.toml").is_file()
 tree[manifest_path] = cargo.encode()
 lock = tree["Cargo.lock"].decode()
 start = lock.index('[[package]]\nname = "semio-renderer-wgpu-scene-canvas2d"')
 end = lock.find('\n[[package]]', start + 1)
 assert end > start
 block = lock[start:end]
 assert ' "semio-framework-job-park",' not in block and ' "semio-framework-io-binary-source",' not in block
 block = block.replace(' "semio-framework-io-base64",\n', ' "semio-framework-io-base64",\n "semio-framework-io-binary-source",\n', 1)
 block = block.replace(' "semio-framework-job",\n', ' "semio-framework-job",\n "semio-framework-job-park",\n', 1)
 lock = lock[:start] + block + lock[end:]
 packages = tomllib.loads(lock)["package"]
 locked = next(item for item in packages if item["name"] == "semio-renderer-wgpu-scene-canvas2d")
 assert "semio-framework-job-park" in locked["dependencies"] and "semio-framework-io-binary-source" in locked["dependencies"]
 tree["Cargo.lock"] = lock.encode()
 assert module_path not in tree and not (root / module_path).exists()
 tree[module_path] = (generated / "canvas-native-raster-integrated-dec13.rs").read_bytes()
 independent_bases = {}
 for path, staged in async_inputs.items():
  assert path not in tree
  if path.endswith("🧵️job/⏱️context/⏸️park/🦀️.rs"):
   peer = generated / "wgpu-canvas-maintenance-guard-dec13-peer.zip"
   assert sha256(peer.read_bytes()).hexdigest() == "a8947576a2d2c56f42360cc30cf8e3361c6130592824f255387496a98bfb7cd4"
   with ZipFile(peer) as captured:
    data = captured.read("peer/093d1c99b4334472bef15b621faa675ca4c5cdc8a2731db6f504035b06197c1e")
   assert sha256(data).hexdigest() == "093d1c99b4334472bef15b621faa675ca4c5cdc8a2731db6f504035b06197c1e"
   independent_bases[path] = sha256(data).hexdigest()
  else:
   independent_bases[path] = sha256((root / path).read_bytes()).hexdigest()
  tree[path] = staged.read_bytes()
 hashes = {path:sha256(data).hexdigest() for path,data in sorted(tree.items())}
 stage["parent"] = {"name": parent.name, "sha256": expected}
 stage["independent_bases"] = independent_bases
 stage["outputs"] = hashes
 stage["guard"] = "Native module is compiled but not adopted by the mounted producer; no app activation, wasm route or wall-time guarantee."
 output = generated / "wgpu-canvas-native-maintenance-integrated-dec13.zip"
 with ZipFile(output, "w", ZIP_DEFLATED) as result:
  result.writestr("stage.json", json.dumps(stage,ensure_ascii=False,sort_keys=True).encode())
  for path,data in sorted(tree.items()): result.writestr("tree/"+path,data)
with ZipFile(output) as check:
 assert check.testzip() is None
 manifest = json.loads(check.read("stage.json"))
 for path,digest in manifest["outputs"].items(): assert sha256(check.read("tree/"+path)).hexdigest()==digest
 print(output.name, sha256(output.read_bytes()).hexdigest(), len(manifest["outputs"]))
