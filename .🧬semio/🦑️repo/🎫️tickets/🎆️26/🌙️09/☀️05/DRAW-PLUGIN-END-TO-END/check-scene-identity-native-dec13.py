"""🧪 Exercise the staged scene crate with its production funding wallet."""
import hashlib, os, subprocess, sys, tempfile, zipfile
from pathlib import Path
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
batched = "--batched" in sys.argv
stage = generated / ("wgpu-mounted-draw-scene-identity-batched-dec13.zip" if batched else "wgpu-mounted-draw-scene-identity-dec13.zip")
expected = "0881b35f31edb3d63023274a712eb025361df3e5d563ddb2ac271d1e42ced6b5" if batched else "8856cb3fb8f632e8b55edd8c4b40979ef3b1453a381a9b7b5e8f44787b93c1fc"
assert hashlib.sha256(stage.read_bytes()).hexdigest() == expected
sys.dont_write_bytecode = True
with tempfile.TemporaryDirectory(prefix="scene-identity-", dir=generated) as temp:
 out = Path(temp)
 with zipfile.ZipFile(stage) as archive:
  for folder, filename in [("📋️prepare", "prepare.rs"), ("🔀️booleans", "booleans.rs")]:
   entry, = [name for name in archive.namelist() if name.endswith(f"/🎬️scene/{folder}/🦀️.rs")]
   content = archive.read(entry)
   (out / filename).write_bytes(content)
   print(filename, hashlib.sha256(content).hexdigest(), flush=True)
 build = (ticket / "build-trace-joint-scene-dec12.py").read_text()
 def replace(source, old, new):
  assert source.count(old) == 1, old
  return source.replace(old,new)
 build = build.replace(str(generated / "trace-joint"), str(out)).replace("/Volumes/draw-trace-joint", str(out))
 build = replace(build, 'stage/"tree"/tree/"📋️prepare/🦀️.rs"', 'stage/"prepare.rs"')
 build = replace(build, 'candidate=stage/"tree"/tree/rel', 'candidate=stage/"booleans.rs"')
 build = replace(build, "[str(rust),", '["repo","tools","exec","--light","rustc","--",')
 build = replace(build, '"--crate-type=rlib",', '"--crate-type=rlib","-Copt-level=1","-Ccodegen-units=1",')
 exec(compile(build + "\nrun.check_returncode()\n", "scene-identity-build", "exec"), {"__file__":__file__})

 root = Path.cwd()
 tree = root / "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any"
 paths = {
  "WALLET":root/"🧰️framework/🔨️modules/◻️2d/🛤️path/🎟️work/🧪️tests/🦀️.rs",
  "STOCK":tree/"🧬️schema/🎬️scene/🔤️text/🧪️tests/🎟️original/🔣️.json",
  "VALID":tree/"🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json",
  "INVALID":tree/"🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/⚠️invalid/🔣️.json",
 }
 test = (ticket/"test-scene-identity-native-dec13.rs").read_text()
 for key, path in sorted(paths.items(), key=lambda item: -len(item[0])):
  assert path.is_file(),path
  test=test.replace(key,str(path))
 lines=(out/"probe.rsp").read_text().splitlines()
 args=[]
 for i,line in enumerate(lines):
  if line=="-L": args += ["-L",lines[i+1]]
  if line.startswith(("semio_framework_job=","semio_framework_value=","semio_s_artifact_draw_drawing_model=")): args += ["--extern",line]
 base=root/".cache/b/r/m/u/l/p43afb/debug/build"
 serde=next(base.glob("serde_json/f02f1cc8e28e2438/out/*.rlib"))
 trace=next(base.glob("semio-framework-trace/0837645e44d337b3/out/*.rmeta"))
 args += ["--extern", "serde_json="+str(serde.with_suffix(".rmeta")), "--extern", "serde_json="+str(serde), "--extern", "semio_framework_trace="+str(trace), "--extern", "semio_framework_trace="+str(trace.with_suffix(".rlib")), "--extern", "semio_s_artifact_draw_drawing_scene="+str(out/"libsemio_s_artifact_draw_drawing_scene.rlib")]
 rsp=out/"test.rsp";rsp.write_text("\n".join(args)+"\n")
 testfile=out/"test.rs";testfile.write_text(test)
 binary=out/"test"
 subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","--test",str(testfile),"-A","warnings","-Cdebuginfo=0","-o",str(binary),"@"+str(rsp)],check=True,env={**os.environ,"TMPDIR":str(out)})
 subprocess.run([str(binary),"--nocapture"],check=True)
