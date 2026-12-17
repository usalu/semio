from pathlib import Path
import subprocess
p=Path(__file__).parent
linked=p/"🗑️generated/snapshot-model-linked"
lib=linked/"libsemio_s_artifact_draw_drawing_model.rlib"
assert lib.exists()
rustc=subprocess.check_output(["rustup","which","--toolchain","nightly-2026-07-20","rustc"],text=True).strip()
out=p/"🗑️generated/hub-draw-root-visit-test"
args=[rustc,"--edition=2021","--test",str(p/"hub-draw-root-visit-test.rs"),"-o",str(out),"-L",f"dependency={linked}","--extern",f"semio_s_artifact_draw_drawing_model={lib.with_suffix(chr(46)+chr(114)+chr(109)+chr(101)+chr(116)+chr(97))}","--extern",f"semio_s_artifact_draw_drawing_model={lib}"]
for d in {x.parent for x in Path(".cache/b/r/m/u/l/pf4b90").rglob("*") if x.suffix in (".rlib",".rmeta",".dylib",".so",".dll")}:args.extend(["-L",f"dependency={d}"])
status=subprocess.run(args).returncode
if status:raise SystemExit(status)
subprocess.run([str(out.resolve())],check=True)
