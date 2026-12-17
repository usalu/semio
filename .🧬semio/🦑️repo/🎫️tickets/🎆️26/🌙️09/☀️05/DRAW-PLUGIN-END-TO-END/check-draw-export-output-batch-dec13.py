"""🧪 Run exact export output methods with the real retained caller and queue."""
from base64 import b64decode, b64encode
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket = Path(__file__).parent.resolve()
repo = ticket.parents[6]
generated = ticket / "🗑️generated"
media = generated / "queue-cold-native"
stage = generated / "wgpu-mounted-draw-export-output-batch-dec13.zip"
capture = generated / "wgpu-mounted-draw-editor-and-raster-dec13-export-output-dependencies-peer.zip"
funded_stage = generated / "wgpu-mounted-draw-export-output-funded-dec13.zip"
assert sha256(funded_stage.read_bytes()).hexdigest() == "20058253e8db4a4281bd3c518ab18c19a27236362f7b23b064e4564eae0fa26f"
assert sha256(stage.read_bytes()).hexdigest() == "de140bd5b5b41a9a9279e259cbbd39806b7138e0957a64b397d3e4c8bef53645"
length = 3_687_893
multiplier = 37
step_divisor = 647
fixture_path = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else None
fixture = fixture_path.read_bytes() if fixture_path is not None else bytes(
    (i * multiplier + i // step_divisor) & 255 for i in range(length))
assert len(fixture) == length
fixture_env = {**os.environ, "EXPORT_TEST_RAW": str(fixture_path)} if fixture_path is not None else os.environ
oracle = b64encode(fixture)

def extract(text):
    return text[text.index(" fn output_input("):text.index(" fn download_demands(")]

with ZipFile(stage) as archive, ZipFile(capture) as peer:
    manifest = json.loads(archive.read("stage.json"))
    guard = json.loads(peer.read("manifest.json"))
    path, = (name for name in manifest["outputs"] if name.endswith("📤️export-document/🧵️export/🦀️.rs"))
    previous_hash = manifest["bases"][path]
    assert not guard["guardFailures"] and guard["effective"][path]["sha256"] == previous_hash
    baseline = peer.read("peer/" + previous_hash)
    batched = archive.read("tree/" + path)
    assert sha256(baseline).hexdigest() == previous_hash and sha256(batched).hexdigest() == manifest["outputs"][path]

with ZipFile(funded_stage) as archive:
    manifest = json.loads(archive.read("stage.json"))
    funded = archive.read("tree/" + path)
    assert sha256(funded).hexdigest() == manifest["outputs"][path]

rsp = (media / "library.rsp").read_text().splitlines()
deps = [arg for arg in rsp if arg.startswith(("-L", "--extern="))]
codec, = (repo / ".cache/b/r/m/u/l/p43afb/debug/build/semio-framework-io-base64").glob("*/out/libsemio_framework_io_base64*.rlib")
deps += [f"--extern=base64_codec={codec}", f"-Ldependency={media}",
         f"--extern=semio_plugin_decl_media={media / 'libsemio_plugin_decl_media.rlib'}"]
if codec.with_suffix(".rmeta").exists():
    deps.append(f"--extern=base64_codec={codec.with_suffix('.rmeta')}")
template = (ticket / "draw-export-output-batch-test-dec13.rs").read_text()
template = template.replace("EFFECT_PATH", str(repo / "🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"))
template = template.replace("FIXTURE_BYTES", str(length)).replace("MULTIPLIER", str(multiplier)).replace("STEP_DIVISOR", str(step_divisor))

rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
results = {}
with TemporaryDirectory(prefix="export-output-batch-", dir=generated) as scratch:
    directory = Path(scratch)
    for name, source in {"baseline": baseline, "batched": batched, "funded": funded}.items():
        code = source.decode()
        constant = next((line for line in code.splitlines() if line.startswith("const OUTPUT_SLICE_STEPS:")), "")
        entry = directory / f"{name}.rs"
        entry.write_text(template.replace("OUTPUT_METHODS", extract(code)).replace("BATCH_CONSTANT", constant))
        executable = directory / name
        options = [str(entry), "--edition=2021", "--test", "-Adead_code", "-Aunused_imports",
                   "-Copt-level=2", "-Cdebuginfo=0", "-o", str(executable), *deps]
        if name != "baseline":
            options.extend(["--cfg", "batched"])
        response = directory / f"{name}.rsp"
        response.write_text("\n".join(options) + "\n")
        subprocess.run([rustc, "@" + str(response)], check=True)
        encoded = directory / f"{name}.b64"
        output = subprocess.check_output([str(executable), "--nocapture", "--test-threads=1"],
                                         env={**fixture_env, "EXPORT_TEST_ENCODED": str(encoded)}, text=True)
        print(name, output, flush=True)
        actual = encoded.read_bytes()
        assert actual == oracle and b64decode(actual, validate=True) == fixture
        stats, = re.findall(r"crossings=(\d+) units=(\d+) work=(\d+) max_batch=(\d+) chunks=(\d+)", output)
        results[name] = dict(zip(("crossings", "units", "work", "max_batch", "chunks"), map(int, stats), strict=True))
        if name == "funded":
            exact_encoded = directory / "exact.b64"
            exact = subprocess.check_output(
                [str(executable), "--nocapture", "--test-threads=1", "export_transport_reconstructs_large_output"],
                env={**fixture_env, "EXPORT_TEST_ENCODED": str(exact_encoded), "EXPORT_TEST_EXACT": "1"}, text=True)
            print("funded exact", exact, flush=True)
            assert exact_encoded.read_bytes() == oracle
            exact_stats, = re.findall(r"crossings=(\d+) units=(\d+) work=(\d+) max_batch=(\d+) chunks=(\d+)", exact)
            results["funded_exact"] = dict(zip(("crossings", "units", "work", "max_batch", "chunks"), map(int, exact_stats), strict=True))
    a, b = results["baseline"], results["batched"]
    assert a["units"] == b["units"] and a["work"] == b["work"] and a["chunks"] == b["chunks"]
    assert results["funded"] == b and results["funded_exact"] == a
    assert b["crossings"] == (a["crossings"] + 15) // 16
print(json.dumps({"decoded_bytes": length, "decoded_sha256": sha256(fixture).hexdigest(), **results}))
