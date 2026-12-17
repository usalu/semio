"""🔬 Exercise real Draw node command handlers using the mounted scene query from cached native libraries."""
from hashlib import sha256
from pathlib import Path
import json
import subprocess
import sys

ticket=Path(__file__).parent.resolve()
generated=ticket/"🗑️generated"
output=generated/"om"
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
args+=["--edition=2024","-A","warnings",mode,"-C","debuginfo=0","-C","strip=debuginfo","-o",str(binary),str(ticket/"editor-native-overlap-move-dec13.rs")]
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
        wanted=[arg.removeprefix("--sha256=") for arg in sys.argv if arg.startswith("--sha256=")]
        if len(wanted)!=1 or len(wanted[0])!=64: raise SystemExit("--browser-input requires --sha256=<browser receipt SHA-256>")
        paths=[arg.removeprefix("--browser-file=") for arg in sys.argv if arg.startswith("--browser-file=")]
        if len(paths)>1: raise ValueError("multiple browser files")
        data=(Path(paths[0]) if paths else generated/"editor-vector-transform-browser-receipt-dec13.json").read_bytes()
        capture_sha=sha256(data).hexdigest()
        if capture_sha!=wanted[0].lower(): raise ValueError("browser receipt SHA-256 mismatch")
        capture=json.loads(data)
        fixture=json.loads((ticket/"editor-vector-transform-workflow-dec13.json").read_text())
        if capture.get("matrix") != [1,0,0,1,30,0]: raise ValueError("browser matrix mismatch")
        colors={row["id"]:row["rgba"] for row in fixture["layers"]};colors["background"]=[0,0,0,0]
        phases={"baseline":"baseline","partial-1":"partial","overlap-1":"overlap","cancelled":"baseline","partial-2":"partial","overlap-2":"overlap","committed":"overlap"}
        for label,phase in phases.items():
            checkpoint=capture["checkpoints"][label]
            if checkpoint["pixels"] != [colors[row[phase]] for row in fixture["samples"]] or not checkpoint["hash"] or checkpoint["stable"] != (label!="committed"): raise ValueError("browser geometry checkpoint mismatch: "+label)
        gestures=[];active=None
        for row in capture["trace"]:
            action=row["action"]
            if action=="canvasPointerDown":
                if active is not None: raise ValueError("overlapping browser gestures")
                active=[row]
            elif active is not None and action in ("canvasPointerMove","canvasPointerUp"):
                active.append(row)
                if action=="canvasPointerUp": gestures.append(active);active=None
        if active is not None or len(gestures)!=2: raise ValueError("browser trace gesture count mismatch")
        expected_actions=["canvasPointerDown","canvasPointerMove","canvasPointerMove","canvasPointerUp"]
        worlds=[fixture["drag"]["press"],fixture["drag"]["intermediate"],fixture["drag"]["release"],fixture["drag"]["release"]]
        for i,gesture in enumerate(gestures):
            if [r["action"] for r in gesture]!=expected_actions or [r["world"] for r in gesture]!=worlds or [bool(r["cancelled"]) for r in gesture]!=[False,False,False,i==0]: raise ValueError("browser pointer trace mismatch")
            for row in gesture: inputs.extend([str(row["world"][0]),str(row["world"][1]),str(int(row["cancelled"]))])
    receipt=json.loads(subprocess.check_output([str(binary),*inputs],text=True,timeout=90))
    expected=json.loads((ticket/"editor-native-overlap-move-dec13.json").read_text())["expected"]
    assert receipt==expected,receipt
    print(json.dumps({"receipt":receipt,"sha":sha256(json.dumps(receipt,separators=(",",":")).encode()).hexdigest(),"browserInputSha":capture_sha}))
