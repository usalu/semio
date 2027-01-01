/** 🧰 Builds an oblique authored IFC solid in the existing mapped fixture context. */
import shape from "./ifc-planar-convex-solid.json";
import {makeMappedAuthoredBox} from "./ifc-authored-box-mapped.ts";
type Point=[number,number,number];
const vec=(a:number[],b:number[])=>b.map((value,i)=>value-a[i]!) as Point;
const cross=([a,b,c]:Point,[x,y,z]:Point):Point=>[b*z-c*y,c*x-a*z,a*y-b*x];
const vector=(point:number[])=>"("+point.map(x=>x+".").join(",")+")";
export async function makePlanarConvexFixture(){
 const initial=await makeMappedAuthoredBox();
 const lines:string[]=[],edgeIds=new Map<string,number>(),faceIds:number[]=[];
 const add=(id:number,body:string)=>{lines.push("#"+id+"="+body+";");return "#"+id;};
 const ref=(id:number)=>"#"+id;
 const vertex=(i:number)=>2750+i,coordinates=(i:number)=>2700+i;
 for(const [i,p] of shape.points.entries()){
  add(coordinates(i),"IFCCARTESIANPOINT("+vector(p)+")");
  add(vertex(i),"IFCVERTEXPOINT("+ref(coordinates(i))+")");
 }
 for(const [i,ring] of shape.faces.entries()){
  const base=2850+16*i,oriented:string[]=[];
  for(const [j,start] of ring.entries()){
   const end=ring[(j+1)%ring.length]!,lo=Math.min(start,end),hi=Math.max(start,end),key=lo+":"+hi;
   let id=edgeIds.get(key);
   if(id===undefined){
    id=2800+2*edgeIds.size;edgeIds.set(key,id);
    add(id,"IFCEDGECURVE("+ref(vertex(lo))+","+ref(vertex(hi))+","+ref(id+1)+",.T.)");
    add(id+1,"IFCPOLYLINE(("+ref(coordinates(lo))+","+ref(coordinates(hi))+"))");
   }
   oriented.push(add(base+j,"IFCORIENTEDEDGE(*,*,"+ref(id)+",."+(start===lo?"T":"F")+".)"));
  }
  const a=shape.points[ring[0]!]!,u=vec(a,shape.points[ring[1]!]!),v=vec(a,shape.points[ring[2]!]!);
  add(base+6,"IFCEDGELOOP(("+oriented.join(",")+"))");
  add(base+7,"IFCFACEOUTERBOUND("+ref(base+6)+",.T.)");
  add(base+8,"IFCDIRECTION("+vector(cross(u,v))+")");
  add(base+9,"IFCDIRECTION("+vector(u)+")");
  add(base+10,"IFCAXIS2PLACEMENT3D("+ref(coordinates(ring[0]!))+","+ref(base+8)+","+ref(base+9)+")");
  add(base+11,"IFCPLANE("+ref(base+10)+")");
  add(base+12,"IFCADVANCEDFACE(("+ref(base+7)+"),"+ref(base+11)+",.T.)");
  faceIds.push(base+12);
 }
 add(2600,"IFCADVANCEDBREP(#2601)");
 add(2601,"IFCCLOSEDSHELL(("+faceIds.map(ref).join(",")+"))");
 const anchor="#46=IFCSHAPEREPRESENTATION(#2,'Body','AdvancedBrep',(#2000));";
 if(initial.split(anchor).length!==2)throw new Error("convex fixture representation changed");
 const redirected=initial.replace(anchor,()=>anchor.replace("#2000","#2600"));
 const end=redirected.lastIndexOf("ENDSEC;");
 return redirected.slice(0,end)+lines.join("\n")+"\n"+redirected.slice(end);
}

