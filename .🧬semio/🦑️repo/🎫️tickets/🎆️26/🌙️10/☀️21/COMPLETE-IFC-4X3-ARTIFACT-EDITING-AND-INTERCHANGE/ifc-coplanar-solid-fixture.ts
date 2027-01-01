/** 🧰 Splits an authored planar IFC face into three connected AdvancedFaces. */
import assert from "node:assert/strict";
import {makePlanarConvexFixture} from "./ifc-planar-convex-solid-fixture.ts";
import fixture from "./ifc-coplanar-solid-cases.json";

export async function makeCoplanarSolidFixture(center:readonly number[]=fixture.center){
 const source=await makePlanarConvexFixture(),lines:string[]=[];
 const add=(id:number,entity:string)=>{lines.push("#"+id+"="+entity+";");return "#"+id;};
 add(3400,"IFCCARTESIANPOINT(("+center.map(x=>Number.isInteger(x)?x+".":String(x)).join(",")+"))");
 add(3401,"IFCVERTEXPOINT(#3400)");
 const ring=[0,2,1],faces=[];
 for(const point of ring){
  add(3410+2*point,"IFCEDGECURVE(#"+(2750+point)+",#3401,#"+(3411+2*point)+",.T.)");
  add(3411+2*point,"IFCPOLYLINE((#"+(2700+point)+",#3400))");
 }
 for(const [index,from] of ring.entries()){
  const to=ring[(index+1)%ring.length]!,base=3430+5*index;
  const next=add(base,"IFCORIENTEDEDGE(*,*,#"+(3410+2*to)+",.T.)");
  const back=add(base+1,"IFCORIENTEDEDGE(*,*,#"+(3410+2*from)+",.F.)");
  const loop=add(base+2,"IFCEDGELOOP((#"+(2850+index)+","+next+","+back+"))");
  const bound=add(base+3,"IFCFACEOUTERBOUND("+loop+",.T.)");
  faces.push(add(base+4,"IFCADVANCEDFACE(("+bound+"),#2861,.T.)"));
 }
 assert.equal(source.split("(#2862,#2878,#2894,#2910)").length,2);
 const updated=source.replace("(#2862,#2878,#2894,#2910)","("+faces.join(",")+",#2878,#2894,#2910)");
 const at=updated.lastIndexOf("ENDSEC;");
 assert.ok(at>0);
 return updated.slice(0,at)+lines.join("\n")+"\n"+updated.slice(at);
}
