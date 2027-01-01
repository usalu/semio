/** 🧰 Authors a closed L-prism from native planar IFC face and edge entities. */
import assert from "node:assert/strict";
import {makeMappedAuthoredBox} from "./ifc-authored-box-mapped.ts";
import fixture from "./ifc-reentrant-shell-cases.json";

type Point=[number,number,number];
const vector=(a:Point,b:Point)=>b.map((value,i)=>value-a[i]!) as Point;
const cross=([a,b,c]:Point,[x,y,z]:Point):Point=>[b*z-c*y,c*x-a*z,a*y-b*x];
const step=(values:Point)=>"("+values.map(x=>Number.isInteger(x)?x+".":String(x)).join(",")+")";

export async function makeReentrantShellFixture(reverse=false){
 const original=await makeMappedAuthoredBox(),lines:string[]=[],edgeIds=new Map<string,number>(),faces:string[]=[];
 const ref=(id:number)=>"#"+id;
 const add=(id:number,entity:string)=>{lines.push(ref(id)+"="+entity+";");return ref(id);};
 const points=fixture.points as Point[];
 for(const [index,point] of points.entries()){
  const coordinates=add(6000+index,"IFCCARTESIANPOINT("+step(point)+")");
  add(6100+index,"IFCVERTEXPOINT("+coordinates+")");
 }
 for(const [index,ring] of fixture.faces.entries()){
  const base=6400+16*index,oriented=[];
  for(const [edge,from] of ring.entries()){
   const to=ring[(edge+1)%ring.length]!,lo=Math.min(from,to),hi=Math.max(from,to),key=lo+":"+hi;
   let id=edgeIds.get(key);
   if(id===undefined){
    id=6200+edgeIds.size*2;
    edgeIds.set(key,id);
    const curve=add(id+1,"IFCPOLYLINE(("+ref(6000+lo)+","+ref(6000+hi)+"))");
    add(id,"IFCEDGECURVE("+ref(6100+lo)+","+ref(6100+hi)+","+curve+",.T.)");
   }
   oriented.push(add(base+edge,"IFCORIENTEDEDGE(*,*,"+ref(id)+",."+(from===lo?"T":"F")+".)"));
  }
  const origin=ring[0]!,a=points[origin]!,u=vector(a,points[ring[1]!]!),v=vector(a,points[ring[2]!]!);
  const loop=add(base+6,"IFCEDGELOOP(("+oriented.join(",")+"))");
  const bound=add(base+7,"IFCFACEOUTERBOUND("+loop+",.T.)");
  const normal=add(base+8,"IFCDIRECTION("+step(cross(u,v))+")");
  const tangent=add(base+9,"IFCDIRECTION("+step(u)+")");
  const frame=add(base+10,"IFCAXIS2PLACEMENT3D("+ref(6000+origin)+","+normal+","+tangent+")");
  const plane=add(base+11,"IFCPLANE("+frame+")");
  faces.push(add(base+12,"IFCADVANCEDFACE(("+bound+"),"+plane+",."+(reverse&&index===4?"F":"T")+".)"));
 }
 add(2600,"IFCADVANCEDBREP(#2601)");
 add(2601,"IFCCLOSEDSHELL(("+faces.join(",")+"))");
 const anchor="#46=IFCSHAPEREPRESENTATION(#2,'Body','AdvancedBrep',(#2000));";
 assert.equal(original.split(anchor).length,2);
 const redirected=original.replace(anchor,()=>anchor.replace("#2000","#2600"));
 const end=redirected.lastIndexOf("ENDSEC;");
 assert.ok(end>0);
 return redirected.slice(0,end)+lines.join("\n")+"\n"+redirected.slice(end);
}
