"""🧪 Verify staged entropy Work settlement and exact reference pixels."""
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile
import json
import os
import re
import shutil
import subprocess
import sys

ticket = Path(__file__).parent.resolve()
root = ticket.parents[6]
generated = ticket / "🗑️generated"
fixture = generated / "jpeg-idct-basis"
archives = {
    "baseline": ("wgpu-mounted-canvas-raster-idct-dec13", "329cdc035634eccf4ef2885c98acf12182d76a20b904af8f85c795af0b614874"),
    "measured": ("wgpu-mounted-canvas-raster-entropy-work-dec13", "26b0a3ffa9b0b691670d876d6e2068990471453b65bf246dc044122c6e05247a"),
}
if "--bounded" in sys.argv:
    archives["measured"] = ("wgpu-mounted-canvas-raster-bounded-work-dec13", "de820e29000a5ff0cd1bfe713012c88084e7d1cc5908ef6fa7a8ca7a650ff358")
prefix = (generated / "jpeg-paged/live-jpeg-profile.rs").read_text().split("#[path = ", 1)[0]
tests = (ticket / "jpeg-idct-basis-test-dec13.rs").read_text().replace(
    "EFFECT_PATH", str(root / "🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs")
)
old = "let t=effect::with_effect(g,1<<20,&mut None,|e|j.advance_one(e));"
new = """let quote=j.next_work_demand();let at=j.at;if cfg!(measured_entropy)&&phase=="entropy"&&quote>1&&turns%97==0{let before=j.progress();let mut marker=None;let held=effect::with_effect(g,quote-1,&mut marker,|e|j.advance_one(e));assert!(held.result.is_ok()&&held.reconciled);assert_eq!(held.work,0);assert_eq!(held.progress.copied_items,0);assert_eq!(j.progress(),before);assert_eq!(j.at,at);assert_eq!(marker,None);}let t=effect::with_effect(g,quote,&mut None,|e|j.advance_one(e));if cfg!(measured_entropy)&&phase=="entropy"{assert_eq!(t.work,u128::from(j.read_since(at)));}"""
assert tests.count(old) == 1
tests = tests.replace(old, new) + "\n" + (ticket / "canvas-jpeg-entropy-receipt-dec13.rs").read_text()
compiler_args = (generated / "jpeg-paged/live-jpeg-profile.rustc").read_text().splitlines()
rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
with TemporaryDirectory(prefix="jpeg-entropy-run-", dir=generated) as folder:
    work = Path(folder)
    captures = {}
    totals = {}
    for mode, (name, expected_archive) in archives.items():
        path = generated / f"{name}.zip"
        assert sha256(path.read_bytes()).hexdigest() == expected_archive
        with ZipFile(path) as archive:
            manifest = json.loads(archive.read("stage.json"))
            jpeg, = (item for item in manifest["outputs"] if item.endswith("📸️jpeg/📥️decode/🦀️.rs"))
            source = archive.read("tree/" + jpeg)
            assert sha256(source).hexdigest() == manifest["outputs"][jpeg]
        decoder = work / f"{mode}.rs"
        decoder.write_bytes(source + b"\n#[cfg(test)] mod bench {use super::*;\n" + tests.encode() + b"\n}\n")
        entry = work / f"{mode}-root.rs"
        entry.write_text(prefix + '\n#[path="' + decoder.as_posix() + '"] mod jpeg;\n')
        executable = work / mode
        args = list(compiler_args)
        args[args.index("--crate-name") + 1] = "jpeg_entropy_" + mode
        args[5] = str(entry)
        args[args.index("-o") + 1] = str(executable)
        args.append("--test")
        if mode == "measured":
            args.extend(["--cfg", "measured_entropy"])
        response = work / f"{mode}.rsp"
        response.write_text("\n".join(args) + "\n")
        subprocess.run([rustc, "@" + str(response)], check=True)
        pixels = work / f"{mode}.rgba"
        env = {**os.environ, "JPEG_INPUT": str(fixture / "mixed.jpg"),
               "JPEG_ORACLE": str(fixture / "mixed.rgba"), "JPEG_OUTPUT": str(pixels)}
        output = subprocess.check_output([str(executable), "--nocapture", "--test-threads=1"], text=True, env=env)
        print(mode, output)
        captures[mode] = pixels.read_bytes()
        totals[mode], = {int(value) for value in re.findall(r" work=(\d+)", output)}
    assert captures["baseline"] == captures["measured"]
    assert totals["measured"] < totals["baseline"] // 2, totals
    print(json.dumps({"work": totals, "pixels_sha256": sha256(captures["measured"]).hexdigest()}))
