import assert from "node:assert/strict";
const edits:Array<[string,string]>=[
  [
    "let axisCache: {owner:Model; source:ModelSource; edit:object; lines:AxisLine[]}",
    "let axisCache: {owner:Model; source:ModelSource; edit:object; revision:number; lines:AxisLine[]}"
  ],
  [
    "if(axisCache&&(model!==axisCache.owner||model.source!==axisCache.source||editIdentity!==axisCache.edit))",
    "if(axisCache&&(model!==axisCache.owner||model.source!==axisCache.source||editIdentity!==axisCache.edit||(model.source.history?.revision??0)!==axisCache.revision))"
  ],
  [
    "axisCache.source===owner.source&&axisCache.edit===editIdentity?axisCache:undefined",
    "axisCache.source===owner.source&&axisCache.edit===editIdentity&&(owner.source.history?.revision??0)===axisCache.revision?axisCache:undefined"
  ],
  [
    "const source=owner.source,edit=editIdentity;\n void operate(\"previewing\",async control=>{\n  try{\n   const snapshot=source.history?await source.history.readSnapshot(editControl(control)):source.snapshot;",
    "const source=owner.source,edit=editIdentity,revision=owner.source.history?.revision??0;\n if(axisCache?.owner===owner&&axisCache.source===source&&axisCache.edit===edit&&axisCache.revision===revision){\n  axisOn=true;updateControls();scheduleDraw();return;\n }\n const focus=document.activeElement===axisToggle?new AbortController():undefined;\n let moved=false;\n const noteInteraction=(event:Event)=>{if(event.isTrusted&&event.target!==axisToggle)moved=true;};\n if(focus)for(const type of [\"pointerdown\",\"keydown\",\"focusin\"])document.addEventListener(type,noteInteraction,{capture:true,signal:focus.signal});\n void operate(\"previewing\",async control=>{\n  try{\n   const snapshot=source.history?await source.history.readSnapshot(editControl(control)):source.snapshot;"
  ],
  [
    "if(model!==owner||owner.source!==source||editIdentity!==edit||owner.typePreview||activeSection(owner)||!placedPreview(owner)?.meshes.length)throw Error(\"axis.stale\");",
    "if(model!==owner||owner.source!==source||editIdentity!==edit||(source.history?.revision??0)!==revision||owner.typePreview||activeSection(owner)||!placedPreview(owner)?.meshes.length)throw Error(\"axis.stale\");"
  ],
  [
    "axisCache={owner,source,edit,lines:result.lines};",
    "axisCache={owner,source,edit,revision,lines:result.lines};"
  ],
  [
    " });\n};\ndirectrixToggle.onclick",
    " }).finally(()=>{\n  if(!focus)return;\n  focus.abort();\n  if(!moved&&model===owner&&owner.source===source&&editIdentity===edit&&(source.history?.revision??0)===revision&&!operation&&!axisToggle.disabled&&document.activeElement===document.body)axisToggle.focus({preventScroll:true});\n });\n};\ndirectrixToggle.onclick"
  ]
];
export function axisReuse(source:string):string{
 for(const [old,replacement] of edits){
  assert.equal(source.split(old).length,2,"Reference-axis source changed");
  source=source.replace(old,()=>replacement);
 }
 return source;
}
