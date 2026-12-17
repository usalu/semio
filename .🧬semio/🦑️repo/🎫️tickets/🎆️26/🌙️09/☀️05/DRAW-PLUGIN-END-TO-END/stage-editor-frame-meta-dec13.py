from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import json,base64
r=Path(__file__).parent
p=r/'🗑️generated/editor-local-preview-guard-dec13.zip';capture=r/'🗑️generated/editor-host-wiring-peer-dec13.zip'
with ZipFile(p) as z: session=z.read('session.ts').decode();scene=z.read('scene.tsx').decode()
base='d2ae760fb60cb7ac6d47c33137347445c12c62b28528b215d3b2384fe353fd51';assert sha256(session.encode()).hexdigest()==base
with ZipFile(capture) as z: entry=z.read('peer/98b55f6b405203d9485fc43749f51d140e38d0db399fe8683ba1036adedc9adb').decode()
def repl(s,a,b):
 assert s.count(a)==1,(a,s.count(a));return s.replace(a,b)
session=repl(session,'class SplitFramePrototype {','export class SplitFramePrototype {')
session=repl(session,'layers:RecordValue[]; ids:Map<string,number>','layers:RecordValue[]; ids:Map<string,number>; meta:RecordValue[]')
session=repl(session,'this.base={text,hash:verifiedHash,layers:value,ids};','this.base={text,hash:verifiedHash,layers:value,ids,meta:value.filter(layer=>layer.role===\"meta\")};')
session=repl(session,'return {kind:\"array\", layers: function*()', 'return {kind:\"array\", meta:[...base.meta,...overlay.filter(layer=>layer.role===\"meta\")], layers: function*()')
session=repl(session,'return {kind:\"frame\",layers:function*()', 'return {kind:\"frame\",meta:[...frame.leading.filter(layer=>layer.role===\"meta\"),...base.meta,...frame.trailing.filter(layer=>layer.role===\"meta\")],layers:function*()')
scene=repl(scene,'import { JsonLayersCanvasSession }','import { JsonLayersCanvasSession, SplitFramePrototype }')
old='  const activeUtility = useMemo(() => {'
new='''  const frameMetaParser = useRef(new SplitFramePrototype());
  const metadataJson = useMemo(() => {
    const base = scene?.layersJson ?? "[]";
    if (!canvasFrame) return base;
    const frame = frameMetaParser.current.prepare(base, canvasFrame.baseHash, canvasFrame.overlayText);
    return frame ? JSON.stringify(frame.meta) : base;
  }, [scene?.layersJson, canvasFrame?.baseHash, canvasFrame?.overlayText]);
  const activeUtility = useMemo(() => {'''
scene=repl(scene,old,new)
scene=repl(scene,'JSON.parse(scene?.layersJson ?? \"[]\") as readonly { readonly role?: string; readonly utility?: string }[]','JSON.parse(metadataJson) as readonly { readonly role?: string; readonly utility?: string }[]')
scene=repl(scene,'}, [scene?.layersJson]);','}, [metadataJson]);')
scene=repl(scene,'scene, emptySceneLabel, onPresencePointerMove','scene, metadataJson, emptySceneLabel, onPresencePointerMove')
entry=repl(entry,'scene, emptySceneLabel, onPresencePointerMove','scene, metadataJson, emptySceneLabel, onPresencePointerMove')
entry=repl(entry,'layersJson={scene.layersJson}','layersJson={metadataJson}')
meta={'session':{'base':base,'candidate':sha256(session.encode()).hexdigest()},'scene':sha256(scene.encode()).hexdigest(),'entry':sha256(entry.encode()).hexdigest()}
out=r/'🗑️generated/editor-frame-meta-dec13.zip'
with ZipFile(out,'w',ZIP_DEFLATED) as z:z.writestr('session.ts',session);z.writestr('scene.tsx',scene);z.writestr('entry.tsx',entry);z.writestr('stage.json',json.dumps(meta))
(r/'🗑️generated/editor-frame-meta-dec13.json').write_text(json.dumps({k:base64.b64encode(v.encode()).decode() for k,v in {'session':session,'scene':scene,'entry':entry}.items()} | {'meta':meta}))
print(out,json.dumps(meta))
