"""🔬 Exercise real Draw node command handlers using the mounted scene query from cached native libraries."""
from hashlib import sha256
from pathlib import Path
import json
import subprocess
import sys

ticket=Path(__file__).parent.resolve()
generated=ticket/"🗑️generated"
output=generated/"nd"
output.mkdir(exist_ok=True)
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
keys="semio_os_kernel semio_plugin semio_s_artifact_draw_drawing_editor_tool semio_s_artifact_draw_drawing_model semio_s_artifact_draw_drawing_mutations semio_s_artifact_draw_drawing_geometry semio_s_artifact_draw_drawing_scene semio_s_artifact_draw_drawing_scene_mounted semio_s_artifact_draw_drawing_scene_paint".split()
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
mode="--emit=metadata" if "--metadata" in sys.argv else "--emit=link"
binary=output/("t.rmeta" if mode.endswith("metadata") else "t")
args+=["--edition=2024","-A","warnings",mode,"-C","debuginfo=0","-C","strip=debuginfo","-o",str(binary),str(ticket/"editor-native-node-command-dec13.rs")]
if mode.endswith("link") and sys.platform=="darwin": args.extend(["-C","link-arg=-Wl,-S,-x"])
response=output/"compile.rsp"
response.write_text("\n".join(args)+"\n")
try:
    subprocess.run(["repo","tools","exec","--light","rustc","--","@"+str(response)],check=True,timeout=300)
finally:
    for intermediate in output.glob("t.*.rcgu.o"): intermediate.unlink()
if mode.endswith("link"):
    inputs=[]
    capture_sha=None
    if "--browser-input" in sys.argv:
        capture=(generated/"editor-cubic-browser-pointer-dec13.json").read_bytes()
        capture_sha=sha256(capture).hexdigest()
        rows=json.loads(capture)
        assert [row["action"] for row in rows]==["canvasPointerDown","canvasPointerMove","canvasPointerMove","canvasPointerUp"]
        assert all(not row["cancelled"] and row["width"]==row["height"]==64 for row in rows)
        assert [row["world"] for row in rows]==[[-8,1],[2,6],[12,11],[12,11]]
        assert all(row["world"]==[row["x"]-32,row["y"]-32] for row in rows)
        inputs=list(map(str,[64,64,*[point for row in rows for point in (row["x"],row["y"])]]))
    receipt=json.loads(subprocess.check_output([str(binary),*inputs],text=True,timeout=90))
    assert receipt=={"id":"curve","target":{"index":1,"point":"control1"},"world":[20,10],
                     "from":[10,20],"to":[20,30],"committed":1,"cancelled":0},receipt
    payload=json.dumps(receipt,separators=(",",":"))+"\n"
    (generated/"editor-native-node-command-receipt-dec13.json").write_text(payload)
    print(json.dumps({"receipt":receipt,"sha":sha256(payload.encode()).hexdigest(),"browserInputSha":capture_sha}))
