/** 🧭 Certifies authored straight IFC line edges and projected planar axes. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {editedSolidPreview} from "./ifc-edited-solid-preview.ts";
import {readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=dirname(appPath),proof=resolve(directory,"../🚪️io/geometry/planar-convex-solid.ts");
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 📐 Checks the infinite authored line, effective edge sense and IFC plane basis. */
export async function planarLinePreview(){
 const {updates}=await editedSolidPreview();
 let text=updates.get(proof)!;
 text=once(text,"import {parseIfc4x3Step, type IfcIoControl}","import {ifcNumber, parseIfc4x3Step, type IfcIoControl}");
 text=once(text,`  const polyline=get(record.args[2],"IFCPOLYLINE",1);
  const points=list(polyline.args[0],2,32).map(item=>point(item,"IFCCARTESIANPOINT"));
  if(!same(points[0]!,vertexAt(sense?start:end))||!same(points.at(-1)!,vertexAt(sense?end:start)))return refuse("edge-endpoint");
  straight(points);`,`  const curve=entities.get(reference(record.args[2])),from=vertexAt(sense?start:end),to=vertexAt(sense?end:start);
  if(curve?.name==="IFCPOLYLINE"){
   const polyline=node(curve.id,"IFCPOLYLINE",1);
   const points=list(polyline.args[0],2,32).map(item=>point(item,"IFCCARTESIANPOINT"));
   if(!same(points[0]!,from)||!same(points.at(-1)!,to))return refuse("edge-endpoint");
   straight(points);
  }else if(curve?.name==="IFCLINE"){
   const line=node(curve.id,"IFCLINE",2),origin=point(line.args[0],"IFCCARTESIANPOINT");
   const dir=get(line.args[1],"IFCVECTOR",2),direction=point(dir.args[0],"IFCDIRECTION");
   const magnitude=dir.args[1],tangent=vector(from,to);
   if(magnitude?.kind!=="real"&&magnitude?.kind!=="integer")return refuse("edge-direction");
   if(!(ifcNumber(magnitude)>0)||!zero(cross(tangent,direction))||inner(tangent,direction)<=0n)return refuse("edge-direction");
   if(!zero(cross(direction,vector(origin,from))))return refuse("edge-line");
  }else return refuse("entity");`);
 text=once(text,`  const origin=point(placement.args[0],"IFCCARTESIANPOINT"),axis=point(placement.args[1],"IFCDIRECTION"),ref=point(placement.args[2],"IFCDIRECTION");
  if(zero(axis)||zero(ref)||inner(axis,ref)!==0n||ring.some(id=>inner(axis,vector(origin,vertexAt(id)))!==0n))return refuse("unbound-plane");`,`  const origin=point(placement.args[0],"IFCCARTESIANPOINT");
  const defaultAxes=placement.args[1]?.kind==="unset"&&placement.args[2]?.kind==="unset";
  if(!defaultAxes&&(placement.args[1]?.kind!=="reference"||placement.args[2]?.kind!=="reference"))return refuse("unbound-plane");
  const axis:Exact=defaultAxes?[0n,0n,1n]:point(placement.args[1],"IFCDIRECTION");
  const ref:Exact=defaultAxes?[1n,0n,0n]:point(placement.args[2],"IFCDIRECTION");
  if(zero(cross(axis,ref))||ring.some(id=>inner(axis,vector(origin,vertexAt(id)))!==0n))return refuse("unbound-plane");`);
 updates.set(proof,text);
 const plan=Array.from(updates,([file,after])=>{
  const before=readR372Ordinary(file);
  assert.ok(Buffer.byteLength(file)<=256,file);
  return {file:relative(process.cwd(),file),before:before===undefined?null:hash(before),after:hash(after),bytes:Buffer.byteLength(after)};
 }).filter(row=>row.before!==row.after);
 return {updates,plan};
}

if(import.meta.main){
 const {updates,plan}=await planarLinePreview();
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-planar-line-preview",
  updates,plan,planFile:"ifc-standalone-r384-plan.json",
 });
}
