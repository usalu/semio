from pathlib import Path
import argparse
import json
import os
import shutil
import subprocess

base = Path(".cache/b/p/m/renderer/513017abe154c7333be5/prototype/cut")
holders = Path("/Users/ueli/.lv/o/3f08/c")
cuts = [
    "60f5a7cccb997a4181120d88e0e8ecac0efa942c2e7e7cef74f95ad8eb256171",
    "054546cd1a18c3a8f57dab177799992ed8f02ac1f899b63acf72f8c55cca3020",
    "f32b508b9ce74c4a2cbbc9b6a5a65adc9b46b24917bfc2442cf6a45c3d6e740c",
    "81102126ef19d92771bf4243e3d145c5b32fc1f280c7890ab570e84e8924b7fc",
]
parser = argparse.ArgumentParser()
parser.add_argument("--older-raster", action="store_true")
if parser.parse_args().older_raster:
    prefixes = ("5eab37c6", "9bff0c15", "0ae88e8d", "73272a7a", "561bb464", "0634496a", "158568db")
    matches = [list(base.glob(prefix + "*")) for prefix in prefixes]
    assert all(len(group) == 1 for group in matches)
    cuts = [group[0].name for group in matches]
keep = [
    "ec93333442c13c2b6d008ca9156358b73291af260af7cf294728e78d0caed5ee",
    "b2de22c69d9fb95efd01a468377afadd6522c080a5de2ccb8cb2836ebcc6652e",
]
files = {"semio-renderer-wgpu-component.js", "semio-renderer-wgpu-component_bg.wasm"}
assert all((base / digest / "wasm/.semio-artifact.json").is_file() for digest in keep)
assert not set(cuts).intersection(keep)
assert Path(".cache/b/p/m/c/b82d38591ddfa1fa147e2879e9c473f5b2ebe34f7bc5d31049443a1dd48fd3c0/browser/prototype/modules/🖨️raster/.semio-artifact.json").is_file()
for digest in cuts:
    p = base / digest
    output = p / "wasm"
    assert not (holders / digest[:12]).exists()
    assert p.is_dir() and not p.is_symlink() and list(p.iterdir()) == [output]
    assert output.is_dir() and not output.is_symlink()
    assert {f.name for f in output.iterdir()} == files | {".semio-artifact.json"}
    assert all(f.is_file() and not f.is_symlink() and f.stat().st_nlink == 1 for f in output.iterdir())
    marker = json.loads((output / ".semio-artifact.json").read_text())
    assert marker["owner"] == "wgpu-renderer:prototype" and set(marker["files"]) == files
    open_handles = subprocess.run(["/usr/sbin/lsof", "-n", "-P", "+D", str(p.resolve())], capture_output=True, text=True)
    assert open_handles.returncode == 1 and not open_handles.stdout.strip(), open_handles.stdout[:1000]
    print(digest, sum(f.stat().st_blocks * 512 for f in output.iterdir()), flush=True)
free_before = shutil.disk_usage(".").free
for digest in cuts:
    shutil.rmtree(base / digest)
print("Host bytes available before", free_before, "after", shutil.disk_usage(".").free)
