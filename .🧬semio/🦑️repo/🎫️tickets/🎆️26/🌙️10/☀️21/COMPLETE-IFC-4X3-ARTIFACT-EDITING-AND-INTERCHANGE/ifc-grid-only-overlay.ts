import assert from "node:assert/strict";
const edits:Array<[string,string,number?]>=[
  [
    "hasTextureMaps: boolean; fileName?",
    "hasTextureMaps: boolean; hasGrid:boolean; fileName?"
  ],
  [
    "\"hasTextureMaps\" | \"openingHosts\"",
    "\"hasTextureMaps\" | \"hasGrid\" | \"openingHosts\""
  ],
  [
    "\"hasTextureMaps\" | \"prismStoreys\"",
    "\"hasTextureMaps\" | \"hasGrid\" | \"prismStoreys\""
  ],
  [
    "let hasTextureMaps = false;",
    "let hasTextureMaps = false, hasGrid = false;"
  ],
  [
    "if (item.name === \"IFCINDEXEDTRIANGLETEXTUREMAP\") hasTextureMaps = true;",
    "if (item.name === \"IFCINDEXEDTRIANGLETEXTUREMAP\") hasTextureMaps = true;\n    if (item.name === \"IFCGRID\") hasGrid = true;"
  ],
  [
    "hasTextureMaps, openingHosts, slabOpenings",
    "hasTextureMaps, hasGrid, openingHosts, slabOpenings",
    3
  ],
  [
    "hasTextureMaps: false, fileName",
    "hasTextureMaps: false, hasGrid:false, fileName"
  ],
  [
    "current.hasTextureMaps = staged.structure.hasTextureMaps;",
    "current.hasTextureMaps = staged.structure.hasTextureMaps;\n      current.hasGrid = staged.structure.hasGrid;"
  ],
  [
    "let axisCache:",
    "type AxisFraming=Pick<Preview,\"bounds\"|\"center\"|\"radius\">;\nlet axisCache:"
  ],
  [
    "revision:number; lines:AxisLine[]}",
    "revision:number; lines:AxisLine[]; framing?:AxisFraming}"
  ],
  [
    "function updateFrameFailure(): void {",
    "function axisFraming(lines:readonly AxisLine[]):AxisFraming|undefined {\n const min:Point=[Infinity,Infinity,Infinity],max:Point=[-Infinity,-Infinity,-Infinity];\n for(const line of lines){\n  for(const point of line.points)for(let axis=0;axis<3;axis++){\n   min[axis]=Math.min(min[axis]!,point[axis]!);\n   max[axis]=Math.max(max[axis]!,point[axis]!);\n  }\n }\n if(![...min,...max].every(Number.isFinite))return;\n const center=min.map((value,axis)=>value/2+max[axis]!/2) as Point;\n const radius=Math.hypot(...max.map((value,axis)=>value/2-min[axis]!/2));\n if(radius>0&&Number.isFinite(radius))return {bounds:{min,max},center,radius};\n}\n\nfunction activeAxis(owner:Model):typeof axisCache {\n if(axisOn&&!owner.typePreview&&!activeSection(owner)&&axisCache?.owner===owner&&axisCache.source===owner.source&&\n    axisCache.edit===editIdentity&&(owner.source.history?.revision??0)===axisCache.revision&&\n    (placedPreview(owner)?.meshes.length||!owner.placed.meshes.length&&axisCache.framing))return axisCache;\n}\n\nfunction referenceAxesAvailable(owner:Model):boolean {\n return !!(placedPreview(owner)?.meshes.length||!owner.placed.meshes.length&&owner.hasGrid);\n}\n\nfunction updateFrameFailure(): void {"
  ],
  [
    "||!!activeSection(model)||!placedPreview(model)?.meshes.length;",
    "||!!activeSection(model)||!referenceAxesAvailable(model);"
  ],
  [
    "axis:axisOn&&!owner.typePreview&&!activeSection(owner)&&!!view.meshes.length&&axisCache?.owner===owner&&axisCache.source===owner.source&&axisCache.edit===editIdentity&&(owner.source.history?.revision??0)===axisCache.revision?axisCache:undefined,",
    "axis:activeAxis(owner),"
  ],
  [
    "if(axisOn){axisOn=false;updateControls();scheduleDraw();return;}",
    "if(axisOn){axisOn=false;if(axisCache?.framing)modelStatus();updateControls();scheduleDraw();return;}"
  ],
  [
    "axisOn=true;updateControls();scheduleDraw();return;",
    "axisOn=true;if(axisCache.framing)modelStatus();updateControls();scheduleDraw();return;"
  ],
  [
    "||owner.typePreview||activeSection(owner)||!placedPreview(owner)?.meshes.length)throw Error(\"axis.stale\");",
    "||owner.typePreview||activeSection(owner)||!referenceAxesAvailable(owner))throw Error(\"axis.stale\");"
  ],
  [
    "   axisCache={owner,source,edit,revision,lines:result.lines};axisOn=true;updateControls();scheduleDraw();",
    "   const lines=owner.placed.meshes.length?result.lines:result.lines.filter(line=>line.kind===\"grid\");\n   const framing=owner.placed.meshes.length?undefined:axisFraming(lines);\n   if(!owner.placed.meshes.length&&!framing)throw Error(\"axis.empty\");\n   axisCache={owner,source,edit,revision,lines,framing};\n   axisOn=true;\n   if(framing){const fitted=fitVisiblePreview();if(fitted)Object.assign(camera,fitted);}\n   updateControls();scheduleDraw();"
  ],
  [
    "try { projection = reusable?.projection ?? previewProjection(settings); }",
    "try { projection = reusable?.projection ?? previewProjection(input.axis?.framing&&!view.meshes.length?{...settings,view:input.axis.framing}:settings); }"
  ],
  [
    "    !shown.faces.length;",
    "    !shown.faces.length&&!shown.input.axis?.framing;"
  ],
  [
    "  if(!view||!(view.work>0)||!view.meshes.length||!Number.isFinite(view.radius)||!(view.radius>0)||!view.center.every(Number.isFinite))return;\n  const {min,max}=view.bounds;",
    "  if(!current||!view)return;\n  const framing=view.work>0&&view.meshes.length?view:activeAxis(current)?.framing;\n  if(!framing||!Number.isFinite(framing.radius)||!(framing.radius>0)||!framing.center.every(Number.isFinite))return;\n  const {min,max}=framing.bounds;"
  ],
  [
    "focusPreviewBounds(view,camera,view.bounds,width,height)",
    "focusPreviewBounds(framing,camera,framing.bounds,width,height)"
  ],
  [
    "(view.meshes.length ? \"ready\" : \"empty\")",
    "(view.meshes.length ? \"ready\" : activeAxis(model)?.framing ? \"gridReady\" : \"empty\")"
  ],
  [
    "empty: \"No supported geometry\",",
    "empty: \"No supported geometry\", gridReady: \"Reference grid visible\","
  ],
  [
    "empty: \"Keine unterstützte Geometrie\",",
    "empty: \"Keine unterstützte Geometrie\", gridReady: \"Referenzraster sichtbar\","
  ],
  [
    "Dashed reference axes show through surfaces. Unavailable in section or type views and without body geometry.",
    "Dashed reference axes show through surfaces. Supported plan grids can be shown on their own. Unavailable in section and type views."
  ],
  [
    "Gestrichelte Referenzachsen sind durch Oberflächen sichtbar. In Schnitt- und Typansichten sowie ohne Körpergeometrie nicht verfügbar.",
    "Gestrichelte Referenzachsen sind durch Oberflächen sichtbar. Unterstützte Ebenenraster lassen sich allein anzeigen. In Schnitt- und Typansichten nicht verfügbar."
  ]
];
export function gridOnly(source:string):string{
 for(const [old,replacement,count=1] of edits){
  assert.equal(source.split(old).length-1,count,old);
  source=source.replaceAll(old,()=>replacement);
 }
 return source;
}

export function identifyGridLines(source:string):string{
 const type="export type AxisLine={productId:";
 const row="result.push({productId:grid.id,representationId:rep.id,itemId:curve.id";
 assert.equal(source.split(type).length,2);
 assert.equal(source.split(row).length,2);
 return source.replace(type,'export type AxisLine={kind?:"grid";productId:').replace(row,'result.push({kind:"grid",productId:grid.id,representationId:rep.id,itemId:curve.id');
}
