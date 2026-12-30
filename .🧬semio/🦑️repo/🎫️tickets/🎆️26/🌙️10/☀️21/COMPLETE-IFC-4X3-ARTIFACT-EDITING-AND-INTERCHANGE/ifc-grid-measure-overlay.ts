import assert from "node:assert/strict";

const appChanges=[
  [
    "pickReferenceGrid, placeReferenceGridLabel, type ReferenceGridTarget,",
    "pickReferenceGrid, placeReferenceGridLabel, measureReferenceGrid, type ReferenceGridMeasureTarget,"
  ],
  [
    "gridTargets:readonly ReferenceGridTarget[];",
    "gridTargets:readonly ReferenceGridMeasureTarget[];"
  ],
  [
    "const gridTargets:ReferenceGridTarget[]=[];",
    "const gridTargets:ReferenceGridMeasureTarget[]=[];"
  ],
  [
    "gridTargets.push({id,start,end});",
    "gridTargets.push({id,start,end,world:line.points});"
  ],
  [
    "function measurementAvailable(): boolean {",
    "function gridMeasurementAvailable():boolean {\n return !!(model&&activeAxis(model)?.framing);\n}\n\nfunction measurementAvailable(): boolean {\n  if(gridMeasurementAvailable())return true;"
  ],
  [
    "  if (measureNotice.textContent !== notice) {",
    "  const grid=gridMeasurementAvailable(),description=locale&&grid?labels[locale].measureGrid:notice;\n  if (measureNotice.textContent !== description) {"
  ],
  [
    "    measureNotice.textContent = notice;\n    measureNotice.hidden = !notice;\n    if (notice) measure.setAttribute",
    "    measureNotice.textContent = description;\n    measureNotice.hidden = !description;\n    if (description) measure.setAttribute"
  ],
  [
    "measureSnap.disabled = !measuring || !!operation || wireframe || surfaceEdges;",
    "measureSnap.disabled = !measuring || !!operation || grid || wireframe || surfaceEdges;"
  ],
  [
    "    measureStatus.textContent = miss ? text.measureMiss + \" · \" + next : next;",
    "    measureStatus.textContent = miss ? (grid?text.measureGridMiss:text.measureMiss) + \" · \" + next : next;"
  ],
  [
    "measureFirst: \"Choose the first point\",",
    "measureGrid:\"Choose two points on visible grid lines. Nearby endpoints snap into place.\", measureGridMiss:\"No visible grid line at this point.\",\n    measureFirst: \"Choose the first point\","
  ],
  [
    "measureFirst: \"Ersten Punkt wählen\",",
    "measureGrid:\"Wählen Sie zwei Punkte auf sichtbaren Rasterlinien. Nahe Endpunkte rasten ein.\", measureGridMiss:\"An diesem Punkt ist keine Rasterlinie sichtbar.\",\n    measureFirst: \"Ersten Punkt wählen\","
  ],
  [
    "if(axisOn){axisOn=false;if(axisCache?.framing)modelStatus();updateControls();scheduleDraw();return;}",
    "if(axisOn){axisOn=false;if(axisCache?.framing){if(measuring)resetMeasurement(true);modelStatus();}updateControls();scheduleDraw();return;}"
  ],
  [
    "const redraw=axisOn;axisCache=undefined;axisOn=false;if(redraw)scheduleDraw();",
    "const redraw=axisOn,grid=!!axisCache.framing;axisCache=undefined;axisOn=false;if(grid&&measuring)resetMeasurement(true);if(redraw)scheduleDraw();"
  ],
  [
    "  const edge = (from: Point",
    "  if(isMeasure&&gridMeasurementAvailable()){\n    const point=measureReferenceGrid(shown.gridTargets,x,y,6*shown.pixelRatio);\n    if(!point){updateMeasurement(true);return;}\n    measured=measured.length===1?[measured[0]!,point]:[point];\n    updateMeasurement();scheduleDraw();return;\n  }\n  const edge = (from: Point"
  ]
];

export function gridMeasureApp(source:string):string {
 for(const [before,after] of appChanges){
  assert.equal(source.split(before!).length,2,before);
  source=source.replace(before!,after!);
 }
 return source;
}

export function gridMeasureRender(source:string):string {
 return source+"\n"+"export type ReferenceGridMeasureTarget=ReferenceGridTarget&{world:readonly [Point,Point]};\n\n/** 📐 Projects a pointer onto a visible authored grid segment and resolves it in model metres. */\nexport function measureReferenceGrid(targets:readonly ReferenceGridMeasureTarget[],x:number,y:number,tolerance:number):Point|undefined{\n let nearest=tolerance*tolerance,chosen:Point|undefined,ambiguous=false;\n for(const {start,end,world} of targets){\n  const u=end[0]-start[0],v=end[1]-start[1],length=u*u+v*v;\n  if(!(length>0)||!Number.isFinite(length))continue;\n  const dx=x-start[0],dy=y-start[1];\n  const fraction=Math.min(1,Math.max(0,(dx*u+dy*v)/length));\n  const distance=(dx-fraction*u)**2+(dy-fraction*v)**2;\n  if(!(distance<=nearest))continue;\n  const nearStart=Math.hypot(dx,dy),nearEnd=Math.hypot(x-end[0],y-end[1]),snap=tolerance/2;\n  const ratio=nearStart<=snap&&nearStart<=nearEnd?0:nearEnd<=snap?1:fraction;\n  const point=world[0].map((value,axis)=>value*(1-ratio)+world[1][axis]!*ratio) as Point;\n  if(!point.every(Number.isFinite))continue;\n  if(distance<nearest||!chosen){nearest=distance;chosen=point;ambiguous=false;}\n  else if(point.some((value,axis)=>Math.abs(value-chosen![axis]!)>Math.max(1e-8,4*Number.EPSILON*Math.abs(value))))ambiguous=true;\n }\n return ambiguous?undefined:chosen;\n}\n\n";
}
