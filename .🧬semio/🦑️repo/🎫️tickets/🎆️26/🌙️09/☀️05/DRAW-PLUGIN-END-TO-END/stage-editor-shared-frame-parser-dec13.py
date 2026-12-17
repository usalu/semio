"""🗂️ Share the retained Draw frame parse between React canvas metadata and painting."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root=Path(__file__).parent/"🗑️generated"
source=root/"draw-editor-sparse-gesture-frame-dec13.zip"
assert sha256(source.read_bytes()).hexdigest()=="ea85e2d4db0172c104df6deb4625c280e7446ec4d332c8fbefe3f050aa3f8965"
with ZipFile(source) as archive:
    entries={name:archive.read(name) for name in archive.namelist()}
manifest=json.loads((root/"editor-composed-sparse-canvas-session-dec13.json").read_text())

def replace(text,old,new):
    assert text.count(old)==1,old
    return text.replace(old,new)

for key in ("📐️Canvas2dHost/🗂️layers-session/","📐️Canvas2dHost/🔶️scene/"):
    path,=(path for path in manifest if key in path)
    entry="tree/"+path
    body=entries[entry].decode()
    assert manifest[path]["body"]==body and sha256(body.encode()).hexdigest()==manifest[path]["sha"]
    if "layers-session" in key:
        body=replace(body,"export class SplitFramePrototype {",'''type PreparedCanvasFrame = {
  kind: "array" | "frame";
  meta: RecordValue[];
  layers(): Iterable<RecordValue>;
};

export class SplitFramePrototype {
  private latest?: { text: string; hash: string; overlay: string; value: PreparedCanvasFrame | undefined };''')
        body=replace(body," prepare(text:string, verifiedHash:string, overlayText:string) {",''' prepare(text: string, verifiedHash: string, overlayText: string): PreparedCanvasFrame | undefined {
  const latest = this.latest;
  if (latest?.text === text && latest.hash === verifiedHash && latest.overlay === overlayText) return latest.value;
  const value = this.prepareFrame(text, verifiedHash, overlayText);
  this.latest = { text, hash: verifiedHash, overlay: overlayText, value };
  return value;
 }

 private prepareFrame(text:string, verifiedHash:string, overlayText:string): PreparedCanvasFrame | undefined {''')
        needle='    private readonly readCanvasFrame?: () => { readonly baseHash: string; readonly overlayText: string } | undefined,'
        body=replace(body,needle,needle+"\n    private readonly splitFrame = new SplitFramePrototype(),")
        body=replace(body,"  private readonly splitFrame = new SplitFramePrototype();\n","")
    else:
        body=replace(body,"const frameMetaParser = useRef(new SplitFramePrototype());","const [frameParser] = useState(() => new SplitFramePrototype());")
        body=replace(body,"frameMetaParser.current.prepare(","frameParser.prepare(")
        body=replace(body,"}, [scene?.layersJson, canvasFrame?.baseHash, canvasFrame?.overlayText]);","}, [scene?.layersJson, canvasFrame?.baseHash, canvasFrame?.overlayText, frameParser]);")
        body=replace(body,"        () => canvasFrameRef.current,","        () => canvasFrameRef.current,\n        frameParser,")
        body=replace(body,"schedulePresenceCamera, shellScope]);","schedulePresenceCamera, shellScope, frameParser]);")
    entries[entry]=body.encode()
    manifest[path]={"sha":sha256(entries[entry]).hexdigest(),"body":body}

stage=json.loads(entries["stage.json"])
stage["id"]="draw-editor-shared-frame-parser-dec13"
stage["title"]="Reuse Canvas Frame Validation Across React Scene and Paint"
entries["stage.json"]=json.dumps(stage,ensure_ascii=False).encode()
out=root/(stage["id"]+".zip")
with ZipFile(out,"w",ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name),entries[name],compress_type=ZIP_DEFLATED)
(root/"editor-composed-shared-frame-parser-dec13.json").write_text(json.dumps(manifest,ensure_ascii=False))
print(json.dumps({"archive":sha256(out.read_bytes()).hexdigest(),"paths":len(stage["bases"])}))
