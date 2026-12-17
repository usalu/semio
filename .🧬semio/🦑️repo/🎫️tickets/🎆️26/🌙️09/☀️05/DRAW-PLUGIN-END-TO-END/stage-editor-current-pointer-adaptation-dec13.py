from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import json,base64
r=Path(__file__).parent
p=r/'🗑️generated/editor-peer-frame-host-dec13.zip';deps=r/'🗑️generated/editor-peer-frame-deps-dec13.zip'
with ZipFile(p) as z: session=z.read('session.ts').decode();scene=z.read('scene.tsx').decode()
assert sha256(session.encode()).hexdigest()=='682fa6d68863582e31ae17161d63f2fb128cc6ffae5d84bf179fc5d61573dd3d'
with ZipFile(deps) as z: prior=z.read('peer/60c4e714adbb03fe83bea69714cc9c8dfb139010fa13a18f44f91de94d752675').decode()
start='/** 📏️ Points of a local drag';end='/** 📤️ The host'
assert prior.count(start)==1 and prior.count(end)==1
visual=prior[prior.index(start):prior.index(end)].replace('export const CANVAS_LOCAL_DRAG_PATH_MAX','const CANVAS_LOCAL_DRAG_PATH_MAX').replace('export function decimatePath','function decimatePath').replace('export function localDragPath','function localDragPath').replace('export function createFrameCoalescer','function createFrameCoalescer')
old='createCanvasPointerGestureLane, createFrameCoalescer, localDragPath, modifiersForSelectionMode';assert session.count(old)==1
session=session.replace(old,'createCanvasPointerGestureLane, modifiersForSelectionMode')
marker='//#region 🔖️Canvas2dHost';assert session.count(marker)==1;session=session.replace(marker,visual+'\n'+marker)
old='      ...(local ? { local } : {}),\n';old=old.replace('\n','\r\n');assert session.count(old)==1;session=session.replace(old,'')
old='''      this.frame.request();
      return;
    }
    this.lane?.offer(this.lastSample);'''
new='''      this.frame.request();
    }
    this.lane?.offer(this.lastSample);'''
old=old.replace('\n','\r\n');new=new.replace('\n','\r\n');assert session.count(old)==1;session=session.replace(old,new)
old='''      if (this.releaseAfterMove && !this.travelled) {
        this.lane.drop();
        return;
      }
      const path = this.endLocalDrag([x, y]);
      this.lane.end(this.lastSample, path ? { ...extra, local: true, path } : extra);'''
new='''      this.endLocalDrag([x, y]);
      this.lane.end(this.lastSample, extra);'''
old=old.replace('\n','\r\n');new=new.replace('\n','\r\n');assert session.count(old)==1;session=session.replace(old,new)
old='''    if (this.localPath) {
      this.endLocalDrag(null);
      this.lane?.drop();
      if (active) this.cancelledGestureAwaitingDown = true;
      return;
    }
    this.lane?.cancel(this.lastSample);'''
new='''    if (this.localPath) this.endLocalDrag(null);
    this.lane?.cancel(this.lastSample);'''
old=old.replace('\n','\r\n');new=new.replace('\n','\r\n');assert session.count(old)==1;session=session.replace(old,new)
meta={'session':{'base':'682fa6d68863582e31ae17161d63f2fb128cc6ffae5d84bf179fc5d61573dd3d','candidate':sha256(session.encode()).hexdigest()},'pointer':'a67118f2283ea958280637555c138c48bca05bb3757aeb4176a8a8fb87f1a72c','scene':sha256(scene.encode()).hexdigest()}
out=r/'🗑️generated/editor-current-pointer-frame-host-dec13.zip'
with ZipFile(out,'w',ZIP_DEFLATED) as z:z.writestr('session.ts',session);z.writestr('scene.tsx',scene);z.writestr('stage.json',json.dumps(meta))
(r/'🗑️generated/editor-current-pointer-frame-host-dec13.json').write_text(json.dumps({'session':base64.b64encode(session.encode()).decode(),'scene':base64.b64encode(scene.encode()).decode(),'meta':meta}))
print(out,json.dumps(meta))
