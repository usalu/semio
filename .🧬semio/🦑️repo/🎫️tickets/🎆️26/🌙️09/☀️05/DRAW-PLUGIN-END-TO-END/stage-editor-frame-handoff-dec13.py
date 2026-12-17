from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import json
r=Path(__file__).parent
capture=r/"🗑️generated/editor-split-lanes-peer-dec13.zip"
base="f02342d4b7449a8440b2a24432dc370b7f9a3a5365485f5113319057d3a0910c"
with ZipFile(capture) as z: raw=z.read("peer/"+base)
assert sha256(raw).hexdigest()==base
source=raw.decode()
helper=(r/"editor-frame-handoff-dec13.ts").read_text().split("\n",2)[2].replace("export function canvasFrameHandoff", "function canvasFrameHandoff")
old='import { surfaceLaneTexts } from "../🚚️surface-scene-lanes/🟦️.ts";'
new='import { surfaceLaneTexts, surfaceSceneLaneText, utf8ByteLength } from "../🚚️surface-scene-lanes/🟦️.ts";'
assert source.count(old)==1
source=source.replace(old,new)
marker="function PagedSurfaceView("
assert source.count(marker)==1
source=source.replace(marker,helper+"\n"+marker)
source=source.replace("const { texts, progress, failed, incompleteMarkers } = useSceneResourceTexts(","const { texts, verified, progress, failed, incompleteMarkers } = useSceneResourceTexts(")
old="      return surfaceKindSceneFromLanes(component.kind, spine, resolved);"
new="""      const { canvasFrame: _untrustedCanvasFrame, ...scene } = surfaceKindSceneFromLanes(component.kind, spine, resolved);
      const canvasFrame = component.kind === "canvas-2d" ? canvasFrameHandoff(record, store, texts, verified) : undefined;
      return canvasFrame ? { ...scene, canvasFrame } : scene;"""
assert source.count(old)==1
source=source.replace(old,new).replace("[record, store, revision, carrierEpoch, lanes, texts, component.kind]", "[record, store, revision, carrierEpoch, lanes, texts, verified, component.kind]")
out=r/"🗑️generated/editor-frame-handoff-stage-dec13.zip"
with ZipFile(out,"w",ZIP_DEFLATED) as z:
 z.writestr("surface-views.tsx",source)
 z.writestr("stage.json",json.dumps({"baseSha256":base,"candidateSha256":sha256(source.encode()).hexdigest(),"requiresReceiverSha256":"0b8998e29dd497b14274e34722039f1050ef152e5eeb11f4678ac2faa84775b3"}))
print(out,sha256(source.encode()).hexdigest())
