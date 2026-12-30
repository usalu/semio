/** 🎛️ Compares geometry draft inputs using their native numeric value. */
import assert from "node:assert/strict";

export function compareNativeGeometryDraft(source:string):string {
  const anchors=[
    ["function diagnosticDraftPending(current:Model):boolean {",
      "function numericGeometryDraftChanged(input:HTMLInputElement,value:number|undefined):boolean {\n  return input.validity.badInput || input.valueAsNumber !== value;\n}\nfunction diagnosticDraftPending(current:Model):boolean {"],
    ["extrusionDepth.validity.badInput||extrusionDepth.value!==String(extrusion.value)",
      "numericGeometryDraftChanged(extrusionDepth,extrusion.value)"],
    ["beamSectionWidth.validity.badInput||beamSectionHeight.validity.badInput||beamSectionWidth.value!==String(extrusion.section.width.value)||beamSectionHeight.value!==String(extrusion.section.height.value)",
      "numericGeometryDraftChanged(beamSectionWidth,extrusion.section.width.value)||numericGeometryDraftChanged(beamSectionHeight,extrusion.section.height.value)"],
    ["(input,index)=>input.validity.badInput||input.value!==String(placement.coordinates[index])",
      "(input,index)=>numericGeometryDraftChanged(input,placement.coordinates[index])"],
  ] as const;
  for(const [before,after] of anchors){
    assert.equal(source.split(before).length,2,before);
    source=source.replace(before,after);
  }
  return source;
}
