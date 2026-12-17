from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import json,base64
r=Path(__file__).parent
base=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost')
paths={'session':base/'🗂️layers-session/🟦️.ts','scene':base/'🔶️scene/🟦️.tsx'}
guards={'session':'35f758ef8a975302c4cbe5151e06897b50d9bcd400cf67844b2785844e562ceb','scene':'3d0ff805a72a67f2d561df8f6d19bf3d2ed1da97852bdddcaeec9e1ca02c2d07'}
s={}
for k,p in paths.items():
 data=p.read_bytes();assert sha256(data).hexdigest()==guards[k];s[k]=data.decode()
proto=(r/'editor-split-frame-prototype-dec13.ts').read_text().split('\n',2)[2].replace('export class SplitFramePrototype','class SplitFramePrototype')
proto=proto.replace('  const patches=new Map<string,Patch>();', '  if (!overlay.leading.every((v:any) => typeof v.id === \"string\" && v.id.length > 0) || !overlay.trailing.every((v:any) => typeof v.id === \"string\" && v.id.length > 0)) return undefined;\n  const patches=new Map<string,Patch>();')
session=s['session']; marker='//#region 🔖️Canvas2dHost';assert session.count(marker)==1
session=session.replace(marker,'import { windowResourceTextDigest } from \"@semio-tech/ui-contract/window-resource\";\n'+proto+'\n'+marker)
old='    private readonly readRasterSources?: () => string | null | undefined,';assert session.count(old)==1
session=session.replace(old,old+'\n    private readonly readCanvasFrame?: () => { readonly baseHash: string; readonly overlayText: string } | undefined,')
old='  private parsedRasterSources: { readonly json: string; readonly sources: ReadonlyMap<string, string> } | null = null;';assert session.count(old)==1
session=session.replace(old,old+'\n  private readonly splitFrame = new SplitFramePrototype();\n  private framedLayers: { json: string; sources: string; frame: string; layers: CanvasLayerRecord[] } | null = null;\n  readCurrentLayers(): CanvasLayerRecord[] { return this.parseLayers(); }')
old='    const sourcesJson = this.readRasterSources?.() ?? \"[]\";\n    if (this.parsedLayers?.json === json'
new='''    const sourcesJson = this.readRasterSources?.() ?? "[]";
    const frame = this.readCanvasFrame?.();
    if (frame) {
      const frameKey = frame.baseHash + ":" + frame.overlayText;
      if (this.framedLayers?.json === json && this.framedLayers.sources === sourcesJson && this.framedLayers.frame === frameKey) return this.framedLayers.layers;
      const prepared = this.splitFrame.prepare(json, frame.baseHash, frame.overlayText);
      if (prepared) {
        const sources = this.rasterSources(sourcesJson);
        const layers = Array.from(prepared.layers(), item => {
          const layer = item as CanvasLayerRecord;
          return layer.image?.assetId ? { ...layer, image: { ...layer.image, src: sources.get(layer.image.assetId) } } : layer;
        });
        this.framedLayers = { json, sources: sourcesJson, frame: frameKey, layers };
        return layers;
      }
    }
    if (this.parsedLayers?.json === json'''
assert session.count(old)==1;session=session.replace(old,new)
scene=s['scene'];old='  const scene = node.canvas2d;';assert scene.count(old)==1
scene=scene.replace(old,old+'\n  const canvasFrame = (scene as (typeof scene & { canvasFrame?: { readonly baseHash: string; readonly overlayText: string } }))?.canvasFrame;\n  const canvasFrameRef = useRef(canvasFrame);\n  canvasFrameRef.current = canvasFrame;')
old='        () => rasterSourcesRef.current,';assert scene.count(old)==1;scene=scene.replace(old,old+'\n        () => canvasFrameRef.current,')
scene=scene.replace('[scene?.layersJson, scene?.rasterSourcesJson, scene?.framing]','[scene?.layersJson, scene?.rasterSourcesJson, scene?.framing, canvasFrame?.baseHash, canvasFrame?.overlayText]')
old='    const json = layersJsonRef.current ?? \"[]\";\n    const cached = layersCacheRef.current;'
scene=scene.replace(old,'    const current = sessionRef.current?.readCurrentLayers();\n    if (current) return current;\n'+old)
out=r/'🗑️generated/editor-canvas-frame-host-dec13.zip';meta={k:{'base':guards[k],'candidate':sha256(v.encode()).hexdigest()} for k,v in {'session':session,'scene':scene}.items()}
with ZipFile(out,'w',ZIP_DEFLATED) as z:
 z.writestr('session.ts',session);z.writestr('scene.tsx',scene);z.writestr('stage.json',json.dumps(meta))
(r/'🗑️generated/editor-canvas-frame-host-dec13.json').write_text(json.dumps({'session':base64.b64encode(session.encode()).decode(),'scene':base64.b64encode(scene.encode()).decode(),'meta':meta}))
print(out,json.dumps(meta))
