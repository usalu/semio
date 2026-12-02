/** 🖐️ Intersects posed hand and forearm triangle meshes with every native basket rail and floor. */
import{readFileSync,writeFileSync}from"node:fs";import{resolve,join}from"node:path";import{Vector3 as V,Triangle,Ray,Box3,Matrix4}from"three";import v from "./basket-reach-vectors.json";
const root=resolve(import.meta.dir,"../../../../../../../"),base=join(root,"🎓️teaching/🏛️architecture/🧍️staffage"),{evaluateDrawing}=await import(join(base,"🔨️modules/🧮️evaluation/🟦️.ts")),{solidOf}=await import(join(base,"🔨️modules/🧊️volume/🟦️.ts")),{tessellateSolid}=await import(join(root,"🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts"));
const folder=join(base,"🗂️catalog/👤️humans",v.asset),read=p=>JSON.parse(readFileSync(p,"utf8")),a=read(join(folder,"🔣️.json")).asset,draw=[];
const descendants=new Set(["forearm-r"]);for(const bone of a.rig.bones)if(descendants.has(bone.parent))descendants.add(bone.id);
const vec=p=>new V(p.x,p.y,p.z);
for(let n=0;n<=120;n++){const time=n/20,s=evaluateDrawing(a,{kind:"clip",clip:v.clip,timeS:time}),o=vec(s.bones.chassis.frame.o),map={};for(const id of descendants){const f=s.bones[id].frame;map[id]=new Matrix4().makeBasis(vec(f.u),vec(f.v),vec(f.w)).setPosition(vec(f.o).sub(o));}draw.push({time,map});}
function geometry(s){const g=tessellateSolid(solidOf(s,s.material),{chordM:.0007,minSegments:12,maxSegments:32}),p=[];for(let i=0;i<g.positions.length;i+=3)p.push(new V(g.positions[i],g.positions[i+1],-g.positions[i+2]));return {id:s.id,bone:s.bone,p,indices:g.indices,box:new Box3().setFromPoints(p)};}
function triangles(g){const faces=[];for(let i=0;i<g.indices.length;i+=3){const t=new Triangle(...g.indices.slice(i,i+3).map(j=>g.p[j]));faces.push({t,box:new Box3().setFromPoints([t.a,t.b,t.c])});}return faces;}
const ray=new Ray(),delta=new V(),hit=new V();
function crosses(a,b){for(const [p,q]of [[a.a,a.b],[a.b,a.c],[a.c,a.a]]){delta.subVectors(q,p);const length=delta.length();if(length<1e-10)continue;ray.set(p,delta.multiplyScalar(1/length));if(ray.intersectTriangle(b.a,b.b,b.c,false,hit)&&p.distanceTo(hit)<=length+1e-8)return true;}return false;}
const rows=[];
for(const style of ["realistic","aquarell","manga","goofy","futuristic","retro"]){
 const r=style==="realistic"?a:read(join(folder,"🎭️styles",style,"🔣️.json")).rendition;
 for(const [scale,vol] of Object.entries(r.volumes)){
  const basket=vol.body.filter(q=>q.id.includes("basket")).map(geometry).map(g=>({...g,triangles:triangles(g)})),parts=vol.body.filter(q=>descendants.has(q.bone)).map(geometry),hits=[];
  for(const {time,map}of draw){for(const part of parts){const matrix=map[part.bone],bounds=part.box.clone().applyMatrix4(matrix),near=basket.filter(b=>bounds.intersectsBox(b.box));if(!near.length)continue;
   const mesh={...part,p:part.p.map(p=>p.clone().applyMatrix4(matrix))};
   for(const g of near){let crossed=false;
    for(let i=0;i<part.indices.length&&!crossed;i+=3){const f=new Triangle(...part.indices.slice(i,i+3).map(j=>mesh.p[j]));if(!g.box.intersectsTriangle(f))continue;
     const fb=new Box3().setFromPoints([f.a,f.b,f.c]);for(const b of g.triangles){if(fb.intersectsBox(b.box)&&(crosses(f,b.t)||crosses(b.t,f))){crossed=true;break;}}}
    if(crossed)hits.push({time,hand:part.id,wall:g.id});
   }
  }}
  rows.push({style,scale,count:hits.length,hits});
 }
}
writeFileSync(join(import.meta.dir,"🗑️generated","basket-wall-intersections.json"),JSON.stringify(rows));console.log(rows.map(r=>[r.style,r.scale,r.count]));if(rows.some(r=>r.count))process.exitCode=1;