/** 🖌️ Keeps native face appearance tied to each triangle of a certified IFC solid. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {subdividedPlanarPreview} from "./ifc-subdivided-planar-preview.ts";
import {readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=dirname(appPath),geometry=resolve(directory,"../🚪️io/geometry");
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}
const appearance=`/** 🎨 Resolves complete authored face colors in certified triangle order. */
import type {IfcGeometryGraph,IfcTriangleMesh} from "../geometry.ts";
import type {IfcRgba} from "./style.ts";

type Appearance = Pick<IfcTriangleMesh,"rgba"|"faceRgba">;
type Certificate = {faces:readonly bigint[];triangleFaces:readonly bigint[];triangles:readonly unknown[];shell:bigint};

/** 🪪 Admits a single shell style or a complete set of independently styled faces. */
export function certifiedSolidAppearance(graph:IfcGeometryGraph,item:bigint,proof:Certificate,owners:bigint[],direct:boolean):Appearance|undefined{
 const indexed=(id:bigint)=>!graph.indexedColoursFor(id).next().done;
 if(owners.some(id=>graph.directStyle(id).kind!=="none"||indexed(id))||
    graph.directStyle(proof.shell).kind!=="none"||indexed(proof.shell)||indexed(item))return;
 const body=graph.directStyle(item);
 if(body.kind==="unsupported")return;
 const palette=new Map<bigint,IfcRgba>();
 for(const face of proof.faces){
  const style=graph.directStyle(face);
  if(style.kind==="unsupported"||indexed(face))return;
  if(style.kind==="color")palette.set(face,style.rgba);
 }
 if(!palette.size)return body.kind==="color"?(direct?{rgba:body.rgba}:undefined):{};
 if(!direct||body.kind!=="none"||palette.size!==proof.faces.length||proof.triangleFaces.length!==proof.triangles.length)return;
 const faceRgba:IfcRgba[]=[];
 for(const face of proof.triangleFaces){
  const color=palette.get(face);
  if(!color)return;
  faceRgba.push(color);
 }
 return {faceRgba};
}

/** 📏 Counts the same mesh values as the ordinary geometry publisher. */
export function certifiedMeshValues(mesh:IfcTriangleMesh){
 return mesh.positions.length*3+mesh.indices.length+(mesh.normals?.length??0)*3+(mesh.normalIndices?.length??0)+(mesh.faceRgba?.length??0)*4;
}
`;

/** 🧩 Shares face provenance and appearance across both native preview routes. */
export async function faceStyledSolidPreview(){
 const {updates}=await subdividedPlanarPreview();
 const apply=(name:string,transform:(source:string)=>string)=>{
  const path=resolve(geometry,name),source=updates.get(path);
  assert.ok(source,path);
  updates.set(path,transform(source));
 };
 apply("planar-convex-solid.ts",source=>{
  const before=" const positions:Point[]=[],index=new Map<bigint,number>(),triangles:Point[]=[];";
  const after=" const positions:Point[]=[],index=new Map<bigint,number>(),triangles:Point[]=[],triangleFaces:bigint[]=[];";
  let s=once(source,before,after);
  s=once(s," for(const {triangles:faceTriangles,normal} of faces.values()){"," for(const [face,{triangles:faceTriangles,normal}] of faces){");
  s=once(s,"   triangles.push([first,middle,last]);","   triangles.push([first,middle,last]);triangleFaces.push(face);");
  return once(s,"vertices:positions,triangles};","vertices:positions,triangles,triangleFaces};");
 });
 apply("authored-closed-solid.ts",source=>{
  let s=once(source,"nodeIds=[...vertices.keys()],triangles:Point[]=[];","nodeIds=[...vertices.keys()],triangles:Point[]=[],triangleFaces:bigint[]=[];");
  s=once(s," for(const {ring,normal:{axis,sign}} of faces.values()){"," for(const [face,{ring,normal:{axis,sign}}] of faces){");
  s=once(s,"  triangles.push([a!,b!,c!],[a!,c!,d!]);","  triangles.push([a!,b!,c!],[a!,c!,d!]);triangleFaces.push(face,face);");
  return once(s,"vertices:world,triangles};","vertices:world,triangles,triangleFaces};");
 });
 apply("authored-solid-world.ts",source=>{
  let s=once(source,'import { certifyIfcPreviewSolid } from "./closed-solid-preview.ts";',
   'import { certifyIfcPreviewSolid } from "./closed-solid-preview.ts";\nimport { certifiedSolidAppearance } from "./certified-solid-appearance.ts";');
  s=once(s,`  const appearance = graph.directStyle(item.id);
  if (appearance.kind === "unsupported" || !graph.indexedColoursFor(item.id).next().done) throw Error("ifc.brep.cap-style");
  for (const id of [productId, representation.id, ...identity]) {
    if (graph.directStyle(id).kind !== "none" || !graph.indexedColoursFor(id).next().done) throw Error("ifc.brep.cap-style");
  }
`,"");
  s=once(s,"  const cap={positions:localMesh.vertices,triangles:localMesh.triangles};",
   '  const appearance=certifiedSolidAppearance(graph,item.id,localMesh,[productId,representation.id],true);\n  if(!appearance)throw Error("ifc.brep.cap-style");\n  const cap={positions:localMesh.vertices,triangles:localMesh.triangles};');
  return once(s,`    scale, transform: Object.freeze(transform), style: appearance.kind === "color" ? "declared-shell-color" as const : "declared-shell-neutral" as const,
    representationItem: graph.ref(items[0]).id,
    ...(appearance.kind === "color" ? {rgba:appearance.rgba} : {}),`,
   `    scale, transform: Object.freeze(transform), style: appearance.faceRgba ? "declared-face-colors" as const : appearance.rgba ? "declared-shell-color" as const : "declared-shell-neutral" as const,
    representationItem: graph.ref(items[0]).id,
    ...appearance,`);
 });
 apply("certified-type-solid.ts",source=>{
  let s=once(source,'import {certifyIfcPreviewSolid} from "./closed-solid-preview.ts";',
   'import {certifyIfcPreviewSolid} from "./closed-solid-preview.ts";\nimport {certifiedMeshValues,certifiedSolidAppearance} from "./certified-solid-appearance.ts";');
  s=once(s,"const values=(mesh:IfcTypePreviewMesh)=>mesh.positions.length*3+mesh.indices.length+(mesh.normals?.length??0)*3+(mesh.normalIndices?.length??0);\n","");
  s=s.replaceAll("sum+values(mesh)","sum+certifiedMeshValues(mesh)").replaceAll("const size=values(mesh);","const size=certifiedMeshValues(mesh);");
  return once(s,`   const entry=graph.lookup(leaf.representationId),items=entry?.args[3],appearance=graph.directStyle(item);
   const directlyRepresented=items?.kind==="aggregate"&&items.value.length===1&&items.value[0]?.kind==="reference"&&items.value[0].value===item;
   const exclusive=[typeId,map,leaf.representationId,...proof.faces].every(id=>graph.directStyle(id).kind==="none"&&graph.indexedColoursFor(id).next().done);
   const usable=appearance.kind==="color"&&directlyRepresented&&exclusive&&graph.indexedColoursFor(item).next().done;
   const mesh={entityId:item,typeId,mapId:map,mappingOrigin:leaf.mappingOrigin,name:type.name,positions,indices,...(usable?{rgba:appearance.rgba}:{})};
   if((appearance.kind!=="none"&&!usable)||!exclusive||!graph.indexedColoursFor(item).next().done){`,`
   const entry=graph.lookup(leaf.representationId),items=entry?.args[3];
   const directlyRepresented=items?.kind==="aggregate"&&items.value.length===1&&items.value[0]?.kind==="reference"&&items.value[0].value===item;
   const appearance=certifiedSolidAppearance(graph,item,proof,[typeId,map,leaf.representationId],directlyRepresented);
   const mesh={entityId:item,typeId,mapId:map,mappingOrigin:leaf.mappingOrigin,name:type.name,positions,indices,...appearance};
   if(!appearance){`);
 });
 apply("certified-placed-preview.ts",source=>{
  let s=once(source,'type IfcExchangeDiagnostic,type extractIfc4x3Triangles','type IfcExchangeDiagnostic,type IfcTriangleMesh,type extractIfc4x3Triangles');
  s=once(s,'import {readIfcAuthoredSolidWorld} from "./authored-solid-world.ts";',
   'import {readIfcAuthoredSolidWorld} from "./authored-solid-world.ts";\nimport {certifiedMeshValues} from "./certified-solid-appearance.ts";');
  s=once(s,"  for(const finding of missing){","  let remaining=(control.maxValues??10_000_000)-meshes.reduce((sum,mesh)=>sum+certifiedMeshValues(mesh),0);\n  for(const finding of missing){");
  return once(s,`    meshes.push({entityId:item,productId:product,name:ifcText(name.args[2]),positions:proof.positions.map(point=>[...point]),indices:proof.triangles.flat(),...(proof.rgba?{rgba:proof.rgba}:{})});
    if(proof.rgba)for(const issue of geometry.diagnostics){`,`
    const mesh:IfcTriangleMesh={entityId:item,productId:product,name:ifcText(name.args[2]),positions:proof.positions.map(point=>[...point]),indices:proof.triangles.flat(),
     ...(proof.rgba?{rgba:proof.rgba}:{}),...(proof.faceRgba?{faceRgba:proof.faceRgba}:{})};
    const values=certifiedMeshValues(mesh);
    if(values>remaining)continue;
    remaining-=values;
    meshes.push(mesh);
    if(proof.rgba||proof.faceRgba)for(const issue of geometry.diagnostics){`);
 });
 updates.set(resolve(geometry,"certified-solid-appearance.ts"),appearance);
 const plan=Array.from(updates,([file,after])=>{
  const before=readR372Ordinary(file);
  assert.ok(Buffer.byteLength(file)<=256,file);
  return {file:relative(process.cwd(),file),before:before===undefined?null:hash(before),after:hash(after),bytes:Buffer.byteLength(after)};
 }).filter(row=>row.before!==row.after);
 return {updates,plan};
}

if(import.meta.main){
 const {updates,plan}=await faceStyledSolidPreview();
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-face-styled-solid-preview",
  updates,plan,planFile:"ifc-standalone-r386-plan.json",
 });
}
