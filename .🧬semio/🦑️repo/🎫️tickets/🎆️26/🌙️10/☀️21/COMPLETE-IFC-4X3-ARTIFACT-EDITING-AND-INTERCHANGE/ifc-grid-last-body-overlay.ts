import assert from "node:assert/strict";

/** 🧭 Retains visible grid controls after the last body is hidden. */
export function source(input:string):string {
 const updates=[
  ['placedPreview(owner)?.meshes.length||!owner.placed.meshes.length&&axisCache.framing||!!owner.isolation&&axisCache.gridBounds.has(owner.isolation.id)','placedPreview(owner)?.meshes.length||!owner.isolation&&axisCache.gridBounds.size>0||!!owner.isolation&&axisCache.gridBounds.has(owner.isolation.id)'],
  ['placedPreview(owner)?.meshes.length||!owner.placed.meshes.length&&owner.hasGrid||owner.isolation&&owner.entities.get(owner.isolation.id)?.typeName==="IFCGRID"','placedPreview(owner)?.meshes.length||!owner.isolation&&owner.hasGrid||owner.isolation&&owner.entities.get(owner.isolation.id)?.typeName==="IFCGRID"'],
  ['hasVisibleAxis(current, axes) ? axes?.framing : undefined','hasVisibleAxis(current, axes) ? axes?.framing??view : undefined'],
  ['current.visibility = visibility;\n    resetMeasurement(!placedPreview(current)?.meshes.length);','current.visibility = visibility;\n    resetMeasurement(!measurementAvailable());'],
  ['if(axisOn){axisOn=false;if(axisCache?.framing){if(measuring)resetMeasurement(true);modelStatus();}updateControls();scheduleDraw();return;}','if(axisOn){axisOn=false;if(measuring&&!surfaceMeasurementAvailable())resetMeasurement(true);modelStatus();updateControls();scheduleDraw();return;}'],
  ['axisOn=true;if(axisCache.framing)modelStatus();updateControls();scheduleDraw();return;','axisOn=true;modelStatus();updateControls();scheduleDraw();return;'],
  ['const redraw=axisOn,grid=!!axisCache.framing;axisCache=undefined;axisOn=false;if(grid&&measuring)resetMeasurement(true);','const redraw=axisOn;axisCache=undefined;axisOn=false;if(measuring&&!surfaceMeasurementAvailable())resetMeasurement(true);'],
 ] as const;
 for(const [before,after] of updates){assert.equal(input.split(before).length,2,before);input=input.replace(before,after)}
 return input;
}
