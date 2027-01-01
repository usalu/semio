/** 🪢 Preserves piecewise-linear native edges shared by two exact planar faces. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar,voidedBrepUpdates} from "./ifc-r394-voided-brep.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const app=resolve(dirname(planar),"../../🧪️prototype/app.ts");
const previous="f86a1e2463016fa5684f282fdfb77204b49f49ae3100a0e13efcae0ddb370112";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 📐 Retains shared authored bends and proves each expanded loop on its original plane. */
export async function bentEdgeUpdates(){
 let source=await Bun.file(planar).text();
 const updates=hash(source)===previous?new Map<string,string>():await voidedBrepUpdates();
 source=updates.get(planar)??source;
 assert.equal(hash(source),previous);
 source=once(source,"Certifies a convex AdvancedBrep made of authored planar faces and straight edge curves.","Certifies AdvancedBrep shells from authored planes and piecewise-linear edge curves.");
 source=once(source,"type Edge = {id:bigint;start:bigint;end:bigint};","type Edge = {id:bigint;start:bigint;end:bigint;bends:bigint[]};");
 source=once(source,"   const vertexAt=(id:bigint)=>vertices.get(id)!;","   const vertexAt=(id:bigint)=>vertices.get(id)!;\n   let subdivisions=0;");
 source=once(source,'    if(curve?.name==="IFCPOLYLINE"){','    const bends:bigint[]=[];\n    if(curve?.name==="IFCPOLYLINE"){');
 source=once(source,`     const points=list(polyline.args[0],2,32).map(item=>point(item,"IFCCARTESIANPOINT"));
     if(!same(points[0]!,from)||!same(points.at(-1)!,to))return refuse("edge-endpoint");
     straight(points);`,`     const points=list(polyline.args[0],2,32).map(value=>({
      id:reference(value),position:point(value,"IFCCARTESIANPOINT"),
     }));
     if(!same(points[0]!.position,from)||!same(points.at(-1)!.position,to))return refuse("edge-endpoint");
     const direction=vector(from,to);
     const bent=points.some(({position})=>!zero(cross(direction,vector(from,position))));
     if(!bent||requireSupportingPlanes)straight(points.map(point=>point.position));
     else{
      const interior=points.slice(1,-1);
      if(!sense)interior.reverse();
      for(const {id,position} of interior){
       if(vertices.size>=128)return refuse("vertex-budget");
       if(vertices.has(id))return refuse("edge-breakpoint-owner");
       vertices.set(id,position);
       bends.push(id);
      }
      subdivisions+=bends.length;
     }`);
 source=once(source,'    const admitted={edge:{id:record.id,start,end},uses:[] as number[]};','    const admitted={edge:{id:record.id,start,end,bends},uses:[] as number[]};');
 source=once(source,'     ring.push(start);closing=end;','     ring.push(start,...(forward?shared.edge.bends:shared.edge.bends.toReversed()));closing=end;');
 source=once(source,'   const euler=vertices.size-edges.size+faces.size-holeCount;','   const euler=vertices.size-(edges.size+subdivisions)+faces.size-holeCount;');
 source=once(source,'   if(withVoids||coplanar||reentrant||concave||holeCount){','   if(withVoids||coplanar||reentrant||concave||holeCount||subdivisions){');
 updates.set(planar,source);
 return updates;
}

if(import.meta.main){
 const updates=await bentEdgeUpdates(),root=dirname(app),source=updates.get(planar)!;
 const plan=[{file:relative(process.cwd(),planar),before:previous,after:hash(source),bytes:Buffer.byteLength(source)}];
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-bent-planar-edges",updates,plan,planFile:"ifc-standalone-r395-plan.json"});
}
