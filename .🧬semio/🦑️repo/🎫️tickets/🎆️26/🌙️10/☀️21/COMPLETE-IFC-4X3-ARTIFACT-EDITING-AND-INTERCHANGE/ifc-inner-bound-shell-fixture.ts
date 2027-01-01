/** 🧰 Authors a rectangular IFC tube with two explicit inner face bounds. */
import assert from "node:assert/strict";
import {makeMappedAuthoredBox} from "./ifc-authored-box-mapped.ts";
import fixture from "./ifc-inner-bound-shell-cases.json";

type Point=[number,number,number];
const vector=(a:Point,b:Point)=>b.map((value,i)=>value-a[i]!) as Point;
const cross=([a,b,c]:Point,[x,y,z]:Point):Point=>[b*z-c*y,c*x-a*z,a*y-b*x];
const step=(values:Point)=>"("+values.map(x=>x+".").join(",")+")";

export async function makeInnerBoundShellFixture(reverseHole=false,displacedHole=false){
 const initial=await makeMappedAuthoredBox(),lines:string[]=[],edgeIds=new Map<string,number>(),faces:string[]=[];
 const ref=(id:number)=>"#"+id;
 const add=(id:number,entity:string)=>{lines.push(ref(id)+"="+entity+";");return ref(id);};
 const points=(fixture.points as Point[]).map(([x,y,z],i):Point=>[x+(displacedHole&&i%8>=4?7:0),y,z]);
 for(const [index,point] of points.entries()){
  const coordinates=add(7000+index,"IFCCARTESIANPOINT("+step(point)+")");
  add(7100+index,"IFCVERTEXPOINT("+coordinates+")");
 }
 for(const [index,surface] of fixture.faces.entries()){
  const base=7400+24*index,bounds:string[]=[];
  for(const [ringIndex,ring] of surface.entries()){
   const oriented:string[]=[];
   for(const [edge,from] of ring.entries()){
    const to=ring[(edge+1)%ring.length]!,lo=Math.min(from,to),hi=Math.max(from,to),key=lo+":"+hi;
    let id=edgeIds.get(key);
    if(id===undefined){
     id=7200+edgeIds.size*2;
     edgeIds.set(key,id);
     const curve=add(id+1,"IFCPOLYLINE(("+ref(7000+lo)+","+ref(7000+hi)+"))");
     add(id,"IFCEDGECURVE("+ref(7100+lo)+","+ref(7100+hi)+","+curve+",.T.)");
    }
    oriented.push(add(base+ringIndex*6+edge,"IFCORIENTEDEDGE(*,*,"+ref(id)+",."+(from===lo?"T":"F")+".)"));
   }
   const loop=add(base+ringIndex*6+4,"IFCEDGELOOP(("+oriented.join(",")+"))");
   const kind=ringIndex?"IFCFACEBOUND":"IFCFACEOUTERBOUND";
   bounds.push(add(base+ringIndex*6+5,kind+"("+loop+",."+(reverseHole&&index===0&&ringIndex===1?"F":"T")+".)"));
  }
  const first=surface[0]!,origin=first[0]!,a=points[origin]!,u=vector(a,points[first[1]!]!),v=vector(a,points[first[2]!]!);
  const normal=add(base+18,"IFCDIRECTION("+step(cross(u,v))+")");
  const tangent=add(base+19,"IFCDIRECTION("+step(u)+")");
  const frame=add(base+20,"IFCAXIS2PLACEMENT3D("+ref(7000+origin)+","+normal+","+tangent+")");
  const plane=add(base+21,"IFCPLANE("+frame+")");
  faces.push(add(base+22,"IFCADVANCEDFACE(("+bounds.join(",")+"),"+plane+",.T.)"));
 }
 add(2600,"IFCADVANCEDBREP(#2601)");
 add(2601,"IFCCLOSEDSHELL(("+faces.join(",")+"))");
 const anchor="#46=IFCSHAPEREPRESENTATION(#2,'Body','AdvancedBrep',(#2000));";
 assert.equal(initial.split(anchor).length,2);
 const source=initial.replace(anchor,()=>anchor.replace("#2000","#2600"));
 const end=source.lastIndexOf("ENDSEC;");
 assert.ok(end>0);
 return source.slice(0,end)+lines.join("\n")+"\n"+source.slice(end);
}
