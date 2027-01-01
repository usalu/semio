/** 🕳️ Builds an authored AdvancedBrep whose inner ClosedShell owns its native cavity. */
import assert from "node:assert/strict";
import {makeMappedAuthoredBox} from "./ifc-authored-box-mapped.ts";
import fixture from "./ifc-voided-planar-brep-cases.json";

type Point=[number,number,number];
const ringIds=[[0,3,2,1],[4,5,6,7],[0,1,5,4],[1,2,6,5],[2,3,7,6],[3,0,4,7]];
const points=([[x,y,z],[X,Y,Z]]:number[][]):Point[]=>[[x,y,z],[X,y,z],[X,Y,z],[x,Y,z],[x,y,Z],[X,y,Z],[X,Y,Z],[x,Y,Z]] as Point[];
const tuple=(point:number[])=>"("+point.map(x=>Number.isInteger(x)?x+".":String(x)).join(",")+")";
const delta=(a:Point,b:Point)=>b.map((point,i)=>point-a[i]!) as Point;
const cross=([a,b,c]:Point,[x,y,z]:Point):Point=>[b*z-c*y,c*x-a*z,a*y-b*x];

export async function makeVoidedPlanarBrepFixture(displacement=0,reverse=false,duplicate=false,second?:number[][]) {
 const initial=await makeMappedAuthoredBox(),lines:string[]=[];
 const ref=(id:number)=>"#"+id;
 const record=(id:number,entity:string)=>{lines.push(ref(id)+"="+entity+";");return ref(id);};
 const shell=(id:number,base:number,corners:Point[],inward:boolean)=>{
  const edges=new Map<string,number>(),faces:string[]=[];
  const coordinates=corners.map((point,index)=>record(base+index,"IFCCARTESIANPOINT("+tuple(point)+")"));
  const vertices=coordinates.map((point,index)=>record(base+8+index,"IFCVERTEXPOINT("+point+")"));
  for(const [index,sourceRing] of ringIds.entries()){
   const ring=inward?[...sourceRing].reverse():sourceRing,offset=base+64+index*12;
   const uses=ring.map((from,i)=>{
    const to=ring[(i+1)%ring.length]!,lo=Math.min(from,to),hi=Math.max(from,to),key=lo+":"+hi;
    let edge=edges.get(key);
    if(edge===undefined){
     edge=base+16+2*edges.size;edges.set(key,edge);
     const line=record(edge+1,"IFCPOLYLINE(("+coordinates[lo]+","+coordinates[hi]+"))");
     record(edge,"IFCEDGECURVE("+vertices[lo]+","+vertices[hi]+","+line+",.T.)");
    }
    return record(offset+i,"IFCORIENTEDEDGE(*,*,"+ref(edge)+",."+(from===lo?"T":"F")+".)");
   });
   const loop=record(offset+4,"IFCEDGELOOP(("+uses.join(",")+"))");
   const bound=record(offset+5,"IFCFACEOUTERBOUND("+loop+",.T.)");
   const a=corners[ring[0]!]!,u=delta(a,corners[ring[1]!]!),v=delta(a,corners[ring[2]!]!);
   const normal=record(offset+6,"IFCDIRECTION("+tuple(cross(u,v))+")");
   const tangent=record(offset+7,"IFCDIRECTION("+tuple(u)+")");
   const placement=record(offset+8,"IFCAXIS2PLACEMENT3D("+coordinates[ring[0]!]+","+normal+","+tangent+")");
   const plane=record(offset+9,"IFCPLANE("+placement+")");
   faces.push(record(offset+10,"IFCADVANCEDFACE(("+bound+"),"+plane+",.T.)"));
  }
  return record(id,"IFCCLOSEDSHELL(("+faces.join(",")+"))");
 };
 const outer=shell(2601,8000,points(fixture.outer),false);
 const inner=shell(2602,8200,points(fixture.inner).map(([x,y,z])=>[x+displacement,y,z]),!reverse);
 const cavities=[inner];
 if(duplicate)cavities.push(inner);
 if(second)cavities.push(shell(2603,8400,points(second),true));
 record(2600,"IFCADVANCEDBREPWITHVOIDS("+outer+",("+cavities.join(",")+"))");
 const anchor="#46=IFCSHAPEREPRESENTATION(#2,'Body','AdvancedBrep',(#2000));";
 assert.equal(initial.split(anchor).length,2);
 const source=initial.replace(anchor,()=>anchor.replace("#2000","#2600")),end=source.lastIndexOf("ENDSEC;");
 assert.ok(end>0);
 return source.slice(0,end)+lines.join("\n")+"\n"+source.slice(end);
}
