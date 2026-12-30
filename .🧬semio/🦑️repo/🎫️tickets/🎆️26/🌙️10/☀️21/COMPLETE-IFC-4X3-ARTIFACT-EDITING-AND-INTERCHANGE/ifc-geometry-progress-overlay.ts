/** ⚙️ Publishes real geometry extraction progress separately from STEP reading. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

export const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
export const appPin="c56fb91d4cb7291ee60e5aa62809a25ec9c20271368299aa269ec064cd759782";
const replace=(s:string,before:string,after:string)=>{
  assert.equal(s.split(before).length,2,before);
  return s.replace(before,()=>after);
};
export function applyGeometryProgress(source:string):string{
  let result=replace(source,'opening: "Reading IFC", preview: "Preparing preview",','opening: "Reading IFC", buildingGeometry: "Building IFC geometry", preview: "Preparing preview",');
  result=replace(result,'opening: "IFC wird gelesen", preview: "Vorschau wird vorbereitet",','opening: "IFC wird gelesen", buildingGeometry: "IFC-Geometrie wird erstellt", preview: "Vorschau wird vorbereitet",');
  result=replace(result,'kind === "opening" && phase === "prototype-preview" ? "preview" :',`kind === "opening" && phase === "prototype-geometry" ? "buildingGeometry" :
      kind === "opening" && phase === "prototype-preview" ? "preview" :`);
  result=replace(result,'  const geometry = await extractIfc4x3Triangles(snapshot, maxWork === undefined ? control : { ...control, booleanEvaluation: { maxWork } });',`  const geometryControl = {
    ...control,
    progress: (event: Parameters<NonNullable<IfcIoControl["progress"]>>[0]) =>
      control.progress?.({ ...event, phase: "prototype-geometry" }),
    ...(maxWork === undefined ? {} : { booleanEvaluation: { maxWork } }),
  };
  geometryControl.progress({phase:"prototype-geometry",completed:0,total:0});
  const geometry = await extractIfc4x3Triangles(snapshot, geometryControl);`);
  result=replace(result,'...control, progress: event => control.progress?.({ ...event, phase: "prototype-preview" }),',
    '...control, progress: event => control.progress?.({ ...event, phase: event.phase === "prototype-geometry" ? event.phase : "prototype-preview" }),');
  return result;
}
export function geometryProgressSource():string{
  const source=readFileSync(app,"utf8");
  assert.equal(createHash("sha256").update(source).digest("hex"),appPin);
  return applyGeometryProgress(source);
}
