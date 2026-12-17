"""🔬 Exercise the existing registered Draw node drag law through the cached native Editor."""
from hashlib import sha256
from pathlib import Path
import subprocess
import sys

ticket=Path(__file__).parent.resolve()
generated=ticket/"🗑️generated"
output=generated/"rd"
output.mkdir(exist_ok=True)
editor=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
unit=editor/"🧪️tests/🔬️unit"
prelude=unit/"🧬️prelude/🦀️.rs"
harness=unit/"🧩️harness/🦀️.rs"
laws=unit/"🎛️selection-laws/🦀️.rs"
law_name="node_drag_previews_without_mutation_and_commits_one_undoable_edit"
for path in [prelude,harness,laws]:
    print(path.parent.name,sha256(path.read_bytes()).hexdigest(),flush=True)
text=laws.read_text()
begin=text.index("async fn "+law_name)
end=text.index("\n}\n",begin)+3
law=text[begin:end]
harness_body=harness.read_text()
prelude_body=prelude.read_text()
begin=prelude_body.index("pub(super) fn retire_owned_fixture_view")
end=prelude_body.index("\n}\n",begin)+3
prelude_body=prelude_body[:begin]+prelude_body[end:]
base_path=Path(".cache/b/r/m/u/l/p43afb/debug/build")
paths={}
args=[]
for source in (generated/"eo/compile.rsp",generated/"pc/semio_s_artifact_draw_drawing_scene_mounted.rsp"):
    flags=source.read_text().splitlines()
    for flag,value in zip(flags,flags[1:]):
        if flag=="-L" and value not in args: args.extend([flag,value])
        if flag=="--extern":
            name,delimiter,file=value.partition("=")
            if delimiter: paths[name]=Path(file)
keys="semio_s_artifact_draw_drawing semio_s_artifact_draw_drawing_editor semio_s_artifact_draw_drawing_editor_interaction semio_s_artifact_draw_drawing_scene_mounted semio_s_artifact_draw_drawing_editor_tool semio_s_artifact_draw_drawing_editor_commands semio_s_artifact_draw_drawing_model semio_s_artifact_draw_drawing_examples semio_s_artifact_draw_drawing_geometry semio_os_kernel semio_plugin semio_framework semio_framework_async_macros semio_framework_pack_json semio_ui_locale serde_json".split()
for key in keys:
    path=paths.get(key)
    if path is None or not path.is_relative_to(base_path.resolve()):
        path,= (base_path/key.replace("_","-")).glob("*/out/lib"+key+"-*.rlib")
    if path.suffix==".dylib":
        args.extend(["--extern",key+"="+str(path.resolve())])
    else:
        for ext in (".rmeta",".rlib"):
            actual=path.with_suffix(ext)
            assert actual.is_file(),actual
            args.extend(["--extern",key+"="+str(actual.resolve())])
        if key in keys[:2] or key=="semio_plugin": print(key,sha256(path.with_suffix(".rlib").read_bytes()).hexdigest(),flush=True)
substitutions="""
extern crate semio_os_kernel as store;
use semio_s_artifact_draw_drawing_editor_interaction as interaction;
use prelude::*;
use harness::*;

#[semio_framework_async_macros::async_test]
"""
code=substitutions+law+"\nmod prelude {\n"+prelude_body+"\n}\nmod harness {\n"+harness_body+"\n}\n"
(output/"t.rs").write_text(code)
mode="--emit=metadata" if "--metadata" in sys.argv else "--emit=link"
binary=output/("t.rmeta" if mode.endswith("metadata") else "t")
args+=["--test","--edition=2024","-A","warnings",mode,"-C","debuginfo=0","-C","strip=debuginfo","-o",str(binary),str(output/"t.rs")]
if mode.endswith("link") and sys.platform=="darwin": args.extend(["-C","link-arg=-Wl,-S,-x"])
response=output/"compile.rsp"
response.write_text("\n".join(args)+"\n")
try:
    subprocess.run(["repo","tools","exec","--light","rustc","--","@"+str(response)],check=True,timeout=300)
finally:
    for intermediate in output.glob("t.*.rcgu.o"): intermediate.unlink()
if mode.endswith("link"):
    subprocess.run([str(binary),"--exact",law_name,"--nocapture"],check=True,timeout=90)
