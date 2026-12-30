import assert from "node:assert/strict";
const edits:Array<[string,string]>=[
  [
    "lines:AxisLine[]; framing?:AxisFraming}",
    "lines:AxisLine[]; framing?:AxisFraming; gridBounds:ReadonlyMap<string,MeshBounds>}"
  ],
  [
    "function activeAxis(owner:Model)",
    "function gridSelectionBounds(lines:readonly AxisLine[]):ReadonlyMap<string,MeshBounds> {\n const byId=new Map<string,AxisLine[]>();\n for(const line of lines){\n  if(line.kind!==\"grid\")continue;\n  const id=String(line.productId),group=byId.get(id);\n  if(group)group.push(line);else byId.set(id,[line]);\n }\n const bounds=new Map<string,MeshBounds>();\n for(const [id,group] of byId){const framing=axisFraming(group);if(framing)bounds.set(id,framing.bounds);}\n return bounds;\n}\n\nfunction activeAxis(owner:Model)"
  ],
  [
    "axisCache={owner,source,edit,revision,lines,framing};",
    "axisCache={owner,source,edit,revision,lines,framing,gridBounds:gridSelectionBounds(lines)};"
  ],
  [
    " const bounds = view.productBounds.get(id) ?? (directrixCache?.selected===id&&directrixVisible(current,view,directrixCache)?directrixCache.bounds:undefined);",
    " const axisBounds=(!current.isolation||current.isolation.id===id)?activeAxis(current)?.gridBounds.get(id):undefined;\n const bounds = view.productBounds.get(id) ?? (directrixCache?.selected===id&&directrixVisible(current,view,directrixCache)?directrixCache.bounds:axisBounds);"
  ],
  [
    "  if (!view || !bounds || focusSelection.disabled) return;\n  const box = canvas.getBoundingClientRect();\n  const next = focusPreviewBounds(view, camera, bounds, box.width, box.height);",
    "  if (!current || !view || !bounds || focusSelection.disabled) return;\n  const box = canvas.getBoundingClientRect(),framing=activeAxis(current)?.framing??view;\n  const next = focusPreviewBounds(framing, camera, bounds, box.width, box.height);"
  ]
];
export function gridFocus(source:string):string{
 for(const [old,replacement] of edits){
  assert.equal(source.split(old).length,2,old);
  source=source.replace(old,()=>replacement);
 }
 return source;
}
