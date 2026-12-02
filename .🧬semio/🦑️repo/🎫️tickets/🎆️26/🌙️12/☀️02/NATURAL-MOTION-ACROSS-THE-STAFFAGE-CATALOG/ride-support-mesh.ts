/** 👟 Checks the lowest vertices of each rendered shoe and wheel through the authored contacts. */
import{readFileSync,writeFileSync}from"node:fs";import{resolve,join}from"node:path";import{Vector3 as V}from"three";import tests from "./ride-support-vectors.json";
const root=resolve(import.meta.dir,"../../../../../../../"),base=join(root,"🎓️teaching/🏛️architecture/🧍️staffage"),{evaluateDrawing}=await import(join(base,"🔨️modules/🧮️evaluation/🟦️.ts")),{solidOf}=await import(join(base,"🔨️modules/🧊️volume/🟦️.ts")),{tessellateSolid}=await import(join(root,"🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts"));const read=p=>JSON.parse(readFileSync(p,"utf8")),out=[];
for(const[kind,v]of Object.entries(tests)){
 const folder=join(base,"🗂️catalog/👤️humans",v.asset),a=read(join(folder,"🔣️.json")).asset,c=a.clips.find(q=>q.id===v.clip),frames=[];
 for(let i=0;i<=Math.round(50*c.durationS);i++){const time=i/50,s=evaluateDrawing(a,{kind:"clip",clip:c.id,timeS:time});frames.push({time,b:s.bones});}
 for(const sty of ["realistic","aquarell","manga","goofy","futuristic","retro"]){
  const r=sty==="realistic"?a:read(join(folder,"🎭️styles",sty,"🔣️.json")).rendition;
  for(const[scale,vol]of Object.entries(r.volumes)){
   const groups=kind==="scooter"?{shoe:q=>["foot-r","toe-r"].includes(q.bone),deckShoe:q=>["foot-l","toe-l"].includes(q.bone),wheelR:q=>q.bone==="wheel-r"||q.id==="tyre-r",wheelF:q=>q.bone==="wheel-f"||q.id==="tyre-f"}:{wheelR:q=>q.bone==="wheel-rear",wheelF:q=>q.bone==="wheel-front"};
   const rows={};for(const[id,select]of Object.entries(groups)){
    const parts=vol.body.filter(select).map(q=>{const mesh=tessellateSolid(solidOf(q,q.material),{chordM:.00015,minSegments:32,maxSegments:80}),points=[];for(let i=0;i<mesh.positions.length;i+=3)points.push(new V(mesh.positions[i],mesh.positions[i+1],-mesh.positions[i+2]));return {id:q.id,p:points,bone:q.bone};});
    let min=Infinity,max=-Infinity,when=0,lowestPart="",probes={};
    for(const{time,b}of frames){const target=kind==="scooter"?(id==="shoe"&&time>=v.plant[0]&&time<=v.plant[1]?0:id==="shoe"&&time<=.8?0:id==="shoe"&&time>2.65?v.deckY:id==="shoe"?null:id==="deckShoe"?v.deckY:0):id==="wheelR"||time<=.6?0:time>=2.2?v.kerbM:null;if(target===null)continue;let low=Infinity,name="";for(const part of parts){const f=b[part.bone].frame;for(const p of part.p){const y=f.o.y+p.x*f.u.y+p.y*f.v.y+p.z*f.w.y;if(y<low){low=y;name=part.id;}}}const x=low-target;if([0,1.16,1.48,1.66,1.9,2.8,3.2].includes(time))probes[time]=x;if(x<min){min=x;when=time;lowestPart=name;}max=Math.max(max,x);}
    rows[id]={min,max,when,lowestPart,probes};
   }const pass=Object.entries(rows).every(([id,r])=>Number.isFinite(r.min)&&Number.isFinite(r.max)&&Math.max(Math.abs(r.min),Math.abs(r.max))<((id==="shoe"||id==="deckShoe")?v.maxShoeGapM:v.maxMeshGapM));out.push({kind,sty,scale,rows,pass});
  }
 }
}
writeFileSync(join(import.meta.dir,"🗑️generated","ride-mesh-"+(process.argv[2]??"live")+".json"),JSON.stringify(out));console.log(out.length+" native rendition/scale checks, "+out.filter(q=>!q.pass).length+" failures");if(out.some(q=>!q.pass))process.exitCode=1;
