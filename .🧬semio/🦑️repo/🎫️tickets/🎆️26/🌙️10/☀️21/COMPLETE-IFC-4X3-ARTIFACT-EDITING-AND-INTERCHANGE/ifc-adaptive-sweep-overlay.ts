/** ⚡ Builds a guarded preview-only adaptive solid intersection overlay. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const artifact = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc");
export const kernel = resolve(artifact, "📐️geometry/🧊️boolean/🟦️.ts");
export const triangulated = resolve(artifact, "🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/triangulated.ts");
const sha = (text: string) => createHash("sha256").update(text).digest("hex");
const replace = (text: string, before: string, after: string) => {
  assert.equal(text.split(before).length, 2, before);
  return text.replace(before, () => after);
};

/** 🧭 Selects a sweep on private preview topology while retaining original pair orientation. */
export function ifcAdaptiveSweepOverlay(): Map<string, string> {
  const ordinary = readFileSync(kernel, "utf8");
  assert.equal(sha(ordinary), "7c8bcd0dbf779c09f5b98cbc96624c78a632593453e0f0a80b018fa0bf0d4056");
  const start = ordinary.indexOf("function* selfIntersectionsSteps(");
  const end = ordinary.indexOf(" const within=", start);
  assert.ok(start >= 0 && end > start);
  let patched = ordinary.slice(0, start) + `function* selfIntersectionsSteps(mesh:SolidMesh,control?:Control,ownedPreview=false):SolidSteps{
 const rows:{ids:SolidTriangle;p:SolidPoint[];normal:SolidPoint;low:number[];high:number[];ordinal?:number}[]=[];
 const adaptive=ownedPreview&&!control&&mesh.triangles.length>=256&&mesh.triangles.length<=100000;
 const lows=[Infinity,Infinity,Infinity],highs=[-Infinity,-Infinity,-Infinity],spans=[0,0,0];
 for(const ids of mesh.triangles){
  yield;
  const p=ids.map(i=>mesh.vertices[i]),normal=polygon(p,control).plane.normal;
  const low=row(control,()=>[0,1,2].map(axis=>Math.min(...p.map(v=>v[axis]))) as SolidPoint);
  const high=row(control,()=>[0,1,2].map(axis=>Math.max(...p.map(v=>v[axis]))) as SolidPoint);
  if(adaptive){
   for(let axis=0;axis<3;axis++){
    lows[axis]=Math.min(lows[axis],low[axis]);
    highs[axis]=Math.max(highs[axis],high[axis]);
    spans[axis]+=high[axis]-low[axis]+2*EPS;
   }
   rows.push({ids,p,normal,low,high,ordinal:rows.length});
  }else rows.push({ids,p,normal,low,high});
 }
 let axis=0;
 if(adaptive){
  const scores=spans.map((span,i)=>(highs[i]-lows[i])/span);
  for(let i=1;i<3;i++)if(Number.isFinite(scores[i])&&scores[i]>scores[axis]*1.25)axis=i;
 }
 yield* sortSolidSteps(rows,(a,b)=>a.low[axis]-b.low[axis]);
` + ordinary.slice(end);
  patched = replace(patched, " for(let i=0;i<rows.length;i++){yield;for(let j=i+1;j<rows.length&&rows[j].low[0]<=rows[i].high[0]+EPS;j++){\n  yield;const a=rows[i],b=rows[j];", ` for(let i=0;i<rows.length;i++){
  yield;
  const left=rows[i];
  for(let j=i+1;j<rows.length;j++){
  const right=rows[j];
  if(axis===0?right.low[0]>left.high[0]+EPS:right.low[axis]-EPS>left.high[axis])break;
  yield;
  const reversed=axis!==0&&(right.low[0]<left.low[0]||right.low[0]===left.low[0]&&right.ordinal!<left.ordinal!);
  const a=reversed?right:left,b=reversed?left:right;
  if(axis!==0&&b.low[0]>a.high[0]+EPS)continue;
`);
  patched = replace(patched, "function* solidMeshSteps(mesh:SolidMesh,control?:Control):SolidSteps{",
    "function* solidMeshSteps(mesh:SolidMesh,control?:Control,ownedPreview=false):SolidSteps{");
  patched = replace(patched, " yield* selfIntersectionsSteps(mesh,control);yield* shellWindingSteps(mesh,edges,control);",
    " yield* selfIntersectionsSteps(mesh,control,ownedPreview);yield* shellWindingSteps(mesh,edges,control);");
  const anchor = "export function* validateSolidMeshSteps(mesh:SolidMesh):SolidSteps{yield* solidMeshSteps(mesh);}";
  patched = replace(patched, anchor, anchor + "\n/** 🔎 Validates freshly built IFC preview topology that has not escaped its creator. */\nexport function* validateOwnedIfcPreviewSolidSteps(mesh:SolidMesh):SolidSteps{yield* solidMeshSteps(mesh,undefined,true);}");
  let topology = readFileSync(triangulated, "utf8");
  topology = replace(topology, "validateTriangleMeshSteps,validateSolidMeshSteps,", "validateTriangleMeshSteps,validateOwnedIfcPreviewSolidSteps,");
  topology = replace(topology, "yield* validateSolidMeshSteps({vertices,triangles});", "yield* validateOwnedIfcPreviewSolidSteps({vertices,triangles});");
  return new Map([[kernel, patched], [triangulated, topology]]);
}
