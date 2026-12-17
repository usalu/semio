from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import json,base64
r=Path(__file__).parent
capture=r/'🗑️generated/editor-split-lanes-peer-dec13.zip';local=r/'🗑️generated/editor-canvas-frame-host-dec13.zip'
peer={'session':'d92122f900c45c894c8944b74bea083da5b9aa1df8b13b7919d74f1f54d36b88','scene':'ed2a59fa593cf38cc2ddfded4f1c70489735c5be9c5a3cbe993edb321daf6364'}
with ZipFile(capture) as z: s={k:z.read('peer/'+h).decode() for k,h in peer.items()}
for k,v in s.items():assert sha256(v.encode()).hexdigest()==peer[k]
with ZipFile(local) as z: loc={k:z.read(k+ext).decode() for k,ext in [('session','.ts'),('scene','.tsx')]}
def between(text,start,end):
 assert text.count(start)==1 and text.count(end)==1
 return text[text.index(start):text.index(end)]
session=s['session']
proto=between(loc['session'],'import { windowResourceTextDigest }','//#region 🔖️Canvas2dHost')
session=session.replace('//#region 🔖️Canvas2dHost',proto+'//#region 🔖️Canvas2dHost')
old='  private readonly imageCache = new Map<string, HTMLImageElement>();';assert session.count(old)==1
session=session.replace(old,old+'\n  private readonly pendingImages = new Map<string, { image: HTMLImageElement; decoded: Promise<void> }>();')
old='    private readonly readInsets?: () => Canvas2dFrameInsets | undefined,';assert session.count(old)==1
session=session.replace(old,old+'\n    private readonly readRasterSources?: () => string | null | undefined,\n    private readonly readCanvasFrame?: () => { readonly baseHash: string; readonly overlayText: string } | undefined,')
start='  private parsedLayers:';end='  renderFrame(): void {'
peerblock=between(session,start,end);localblock=between(loc['session'],start,end)
session=session.replace(peerblock,localblock)
old='layer.segments?.length || layer.text || layer.image?.src)';assert session.count(old)==1
session=session.replace(old,'layer.segments?.length || layer.text || layer.image?.src || layer.image?.assetId)')
scene=s['scene'];old='  const scene = node.canvas2d;';assert scene.count(old)==1
scene=scene.replace(old,old+'\n  const canvasFrame = (scene as (typeof scene & { canvasFrame?: { readonly baseHash: string; readonly overlayText: string } }))?.canvasFrame;\n  const canvasFrameRef = useRef(canvasFrame);\n  canvasFrameRef.current = canvasFrame;')
old='        () => rasterSourcesRef.current,';assert scene.count(old)==1;scene=scene.replace(old,old+'\n        () => canvasFrameRef.current,')
old='[scene?.layersJson, scene?.rasterSourcesJson, scene?.framing]';assert scene.count(old)==1
scene=scene.replace(old,'[scene?.layersJson, scene?.rasterSourcesJson, scene?.framing, canvasFrame?.baseHash, canvasFrame?.overlayText]')
old='    const json = layersJsonRef.current ?? \"[]\";\n    const cached = layersCacheRef.current;';assert scene.count(old)==1
scene=scene.replace(old,'    const current = sessionRef.current?.readCurrentLayers();\n    if (current) return current;\n'+old)
meta={k:{'base':peer[k],'candidate':sha256(v.encode()).hexdigest()} for k,v in {'session':session,'scene':scene}.items()}
out=r/'🗑️generated/editor-peer-frame-host-dec13.zip'
with ZipFile(out,'w',ZIP_DEFLATED) as z:
 z.writestr('session.ts',session);z.writestr('scene.tsx',scene);z.writestr('stage.json',json.dumps(meta))
(r/'🗑️generated/editor-peer-frame-host-dec13.json').write_text(json.dumps({'session':base64.b64encode(session.encode()).decode(),'scene':base64.b64encode(scene.encode()).decode(),'meta':meta}))
print(out,json.dumps(meta))
