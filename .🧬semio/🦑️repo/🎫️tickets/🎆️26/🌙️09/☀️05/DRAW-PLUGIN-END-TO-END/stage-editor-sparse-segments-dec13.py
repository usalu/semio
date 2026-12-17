from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import json,base64
r=Path(__file__).parent
p=r/'🗑️generated/draw-editor-verified-frame-canvas-backends-dec13.zip';base='9da9373eb09f03fbd735868f81e3188ca56e4fba82b8c6a59ad7a38b7a5490d6'
with ZipFile(p) as z:
 names=[n for n in z.namelist() if '/🗂️layers-session/🟦️.ts' in n];assert len(names)==1;body=z.read(names[0]).decode()
assert sha256(body.encode()).hexdigest()==base
def change(old,new):
 global body
 assert body.count(old)==1,(old,body.count(old));body=body.replace(old,new)
change('type Patch = { id: string; transform?: number[]; segments?: unknown[] };','type Patch = { id: string; transform?: number[]; segments?: unknown[]; segmentEdits?: { index: number; segment: unknown }[] };')
change('layers:RecordValue[]; ids:Map<string,number>; meta:RecordValue[]','layers:RecordValue[]; ids:Map<string,number>; byId:Map<string,RecordValue>; meta:RecordValue[]')
change('const ids=new Map<string,number>();\n   for(const l of value) if(typeof l.id===\"string\") ids.set(l.id,(ids.get(l.id)??0)+1);','const ids=new Map<string,number>(),byId=new Map<string,RecordValue>();\n   for(const l of value) if(typeof l.id===\"string\") { ids.set(l.id,(ids.get(l.id)??0)+1); byId.set(l.id,l); }')
change('layers:value,ids,meta:', 'layers:value,ids,byId,meta:')
change('![\"id\",\"transform\",\"segments\"].includes(k)', '![\"id\",\"transform\",\"segments\",\"segmentEdits\"].includes(k)')
change('(p.transform===undefined && p.segments===undefined)', '(p.transform===undefined && p.segments===undefined && p.segmentEdits===undefined)')
old='''   if(p.segments!==undefined && (!Array.isArray(p.segments) || !p.segments.every(segment))) return undefined;
   patches.set(p.id,p as Patch);'''
new='''   if(p.segments!==undefined && (!Array.isArray(p.segments) || !p.segments.every(segment))) return undefined;
   if(p.segmentEdits!==undefined) {
    if(p.segments!==undefined || !Array.isArray(p.segmentEdits)) return undefined;
    const original=base.byId.get(p.id)?.segments;
    if(!Array.isArray(original)) return undefined;
    const indices=new Set<number>();
    for(const edit of p.segmentEdits) {
     if(!obj(edit) || Object.keys(edit).length!==2 || !("index" in edit) || !("segment" in edit) || !Number.isSafeInteger(edit.index) || edit.index<0 || edit.index>=original.length || indices.has(edit.index) || !segment(edit.segment) || !obj(original[edit.index]) || original[edit.index].kind!==edit.segment.kind) return undefined;
     indices.add(edit.index);
    }
   }
   patches.set(p.id,p as Patch);'''
change(old,new)
old='''yield patch ? {...layer,...(patch.transform===undefined?{}:{transform:patch.transform}),...(patch.segments===undefined?{}:{segments:patch.segments})} : layer;'''
new='''if(!patch) {yield layer;continue;} const segments=patch.segmentEdits===undefined ? patch.segments : [...(layer.segments as unknown[])]; if(patch.segmentEdits) for(const edit of patch.segmentEdits) segments![edit.index]=edit.segment; yield {...layer,...(patch.transform===undefined?{}:{transform:patch.transform}),...(segments===undefined?{}:{segments})};'''
change(old,new)
meta={'base':base,'candidate':sha256(body.encode()).hexdigest(),'entry':names[0]}
out=r/'🗑️generated/editor-sparse-segments-dec13.zip'
with ZipFile(out,'w',ZIP_DEFLATED) as z:z.writestr('session.ts',body);z.writestr('stage.json',json.dumps(meta))
(r/'🗑️generated/editor-sparse-segments-dec13.json').write_text(json.dumps({'session':base64.b64encode(body.encode()).decode(),'meta':{'session':meta}}))
print(out,json.dumps(meta))
