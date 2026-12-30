import assert from "node:assert/strict";
const edits:Array<[string,string]>=[
  [
    "import { drawMeasurement, drawPreview,",
    "import { drawMeasurement, drawPreview, pickReferenceGrid, type ReferenceGridTarget,"
  ],
  [
    "projection: ReturnType<typeof previewProjection>; pickIndex?: PreviewPickIndex;",
    "projection: ReturnType<typeof previewProjection>; gridTargets:readonly ReferenceGridTarget[]; pickIndex?: PreviewPickIndex;"
  ],
  [
    "wireframe: settings.wireframe, projection, pickIndex };",
    "wireframe: settings.wireframe, projection, gridTargets, pickIndex };"
  ],
  [
    "    if (isMeasure) updateMeasurement(true);\n  };",
    "    if (isMeasure) updateMeasurement(true);\n    else if(shown.gridTargets.length){\n      const target=pickReferenceGrid(shown.gridTargets,x,y,6*shown.pixelRatio);\n      if(target&&target!==committedEntity)requestOrdinarySelection(target,canvas,valid);\n    }\n  };"
  ],
  [
    "Supported plan grids can be shown on their own.",
    "Select a grid by clicking an exposed line."
  ],
  [
    "Unterstützte Ebenenraster lassen sich allein anzeigen.",
    "Klicken Sie auf eine freiliegende Rasterlinie, um das Raster auszuwählen."
  ],
  [
    "    if(input.axis){context.save();try{context.strokeStyle=\"#df2e97\";context.lineWidth=2*pixelRatio;context.setLineDash([6*pixelRatio,4*pixelRatio]);for(const line of input.axis.lines){const id=String(line.productId);if(current.visibility?.hidden.has(id)||current.isolation&&current.isolation.id!==id)continue;const a=projection.project(line.points[0]),b=projection.project(line.points[1]);if(![...a,...b].every(Number.isFinite))continue;context.beginPath();context.moveTo(a[0],a[1]);context.lineTo(b[0],b[1]);context.stroke();}}finally{context.restore();}}",
    "    const gridTargets:ReferenceGridTarget[]=[];\n    if(input.axis){\n      context.save();\n      try{\n        context.strokeStyle=\"#df2e97\";\n        context.setLineDash([6*pixelRatio,4*pixelRatio]);\n        for(const line of input.axis.lines){\n          const id=String(line.productId);\n          if(current.visibility?.hidden.has(id)||current.isolation&&current.isolation.id!==id)continue;\n          const start=projection.project(line.points[0]),end=projection.project(line.points[1]);\n          if(!start.every(Number.isFinite)||!end.every(Number.isFinite))continue;\n          const grid=line.kind===\"grid\";\n          if(grid&&current.entities.has(id))gridTargets.push({id,start,end});\n          context.lineWidth=(grid&&id===committedEntity?3:2)*pixelRatio;\n          context.beginPath();context.moveTo(start[0],start[1]);context.lineTo(end[0],end[1]);context.stroke();\n        }\n      }finally{context.restore();}\n    }"
  ]
];
export function gridPick(source:string):string{
 for(const [old,replacement] of edits){
  assert.equal(source.split(old).length,2,old);
  source=source.replace(old,()=>replacement);
 }
 return source;
}
export function gridPickRenderer(source:string):string{return source+"\n"+"export type ReferenceGridTarget={id:string;start:Point;end:Point};\n\n/** 📐 Find the nearest projected grid segment within the pointer tolerance. */\nexport function pickReferenceGrid(targets:readonly ReferenceGridTarget[],x:number,y:number,tolerance:number):string|undefined {\n let nearest=tolerance*tolerance,id:string|undefined,ambiguous=false;\n for(const {id:target,start,end} of targets){\n  const u=end[0]-start[0],v=end[1]-start[1],length=u*u+v*v;\n  if(!(length>0)||!Number.isFinite(length))continue;\n  const dx=x-start[0],dy=y-start[1];\n  const fraction=Math.min(1,Math.max(0,(dx*u+dy*v)/length));\n  const distance=(dx-fraction*u)**2+(dy-fraction*v)**2;\n  if(distance<nearest){nearest=distance;id=target;ambiguous=false;}\n  else if(distance===nearest&&id!==target)ambiguous=true;\n }\n return ambiguous?undefined:id;\n}\n";}
