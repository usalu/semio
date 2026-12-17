from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import json,base64
r=Path(__file__).parent
p=r/'🗑️generated/editor-current-pointer-frame-host-dec13.zip'
with ZipFile(p) as z: session=z.read('session.ts').decode();scene=z.read('scene.tsx').decode()
base='483212ccbcd32dacef81aeb630cb16d827bfcbbcbc68c2538dbc50ce418e0ae0';assert sha256(session.encode()).hexdigest()==base
marker='  private previewPick(x: number, y: number): void {';assert session.count(marker)==1
helper='''  private localPreviewSafe(): boolean {
    return this.parseLayers().every(layer => {
      if (layer.role === "meta" || layer.role === "overlay" || (layer as { readonly overlay?: boolean }).overlay === true) return true;
      if (layer.id === undefined || layer.visible === false || layer.segments?.length || layer.image || layer.text || layer.clipRect || layer.clipPaths?.length || layer.clipPolygons?.length || layer.groups?.length) return false;
      if (layer.transform && (layer.transform.length !== 6 || layer.transform.some((value, index) => value !== [1, 0, 0, 1, 0, 0][index]))) return false;
      if (layer.kind === "circle") return [layer.x, layer.y, layer.width, layer.height].every(Number.isFinite);
      if (layer.kind === "line") return [layer.x0, layer.y0, layer.x1, layer.y1].every(Number.isFinite);
      return false;
    });
  }

'''
session=session.replace(marker,helper+marker)
old='  private previewPick(x: number, y: number): void {';session=session.replace(old,old+'\n    if (!this.localPreviewSafe()) { this.clearPendingSelection(true); return; }')
old='  private previewRegion(shape: "rectangle" | "lasso", path: readonly (readonly [number, number])[]): void {';assert session.count(old)==1;session=session.replace(old,old+'\n    if (!this.localPreviewSafe()) { this.clearPendingSelection(true); return; }')
meta={'session':{'base':base,'candidate':sha256(session.encode()).hexdigest()},'pointer':'a67118f2283ea958280637555c138c48bca05bb3757aeb4176a8a8fb87f1a72c','scene':sha256(scene.encode()).hexdigest()}
out=r/'🗑️generated/editor-local-preview-guard-dec13.zip'
with ZipFile(out,'w',ZIP_DEFLATED) as z:z.writestr('session.ts',session);z.writestr('scene.tsx',scene);z.writestr('stage.json',json.dumps(meta))
(r/'🗑️generated/editor-local-preview-guard-dec13.json').write_text(json.dumps({'session':base64.b64encode(session.encode()).decode(),'scene':base64.b64encode(scene.encode()).decode(),'meta':meta}))
print(out,json.dumps(meta))
