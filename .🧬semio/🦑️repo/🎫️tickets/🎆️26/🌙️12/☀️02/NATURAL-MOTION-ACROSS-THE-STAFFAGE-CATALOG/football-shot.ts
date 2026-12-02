/** ⚽ Fit the strike to the lower front corner of the native crossbar mesh and model ground rebounds under gravity. */
import {readFileSync,writeFileSync} from "node:fs";import {join,resolve} from "node:path";import {Vector3,Triangle} from "three";
import {solidOf} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import {tessellateSolid} from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import {validateAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
import {native,solveChain} from "./animal-rig";import fixture from "./football-shot-vectors.json";
export const folder="🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/used-football-goal",file=join(folder,"🔣️.json");
export function crossbar(a,c){
 const sample=native(a,c,.24).s,frame=solveChain(a.rig,sample.offsets,sample.root).crossbar.frame,solid=a.volumes["50"].body.find(x=>x.id==="crossbar"),mesh=tessellateSolid(solidOf(solid,solid.material),{chordM:.0001,minSegments:32,maxSegments:96});
 const vertices=Array.from({length:mesh.positions.length/3},(_,i)=>{const [x,y,z]=Array.from(mesh.positions.slice(i*3,i*3+3));return new Vector3(...frame.o).addScaledVector(new Vector3(...frame.u),x).addScaledVector(new Vector3(...frame.v),y).addScaledVector(new Vector3(...frame.w),-z);});
 const tris=[];for(let i=0;i<mesh.indices.length;i+=3){const v=[0,1,2].map(j=>vertices[mesh.indices[i+j]]);if(v.every(p=>p.z<1.46)||v.every(p=>p.z>1.74))continue;tris.push(new Triangle(...v));}
 return p=>{let best=Infinity,closest;const hit=new Vector3();for(const tri of tris){tri.closestPointToPoint(p,hit);const d=p.distanceTo(hit);if(d<best){best=d;closest=hit.clone();}}return {distance:best,point:closest};};
}
if(import.meta.main){
 const raw=readFileSync(file,"utf8"),doc=JSON.parse(raw),a=doc.asset,c=a.clips.find(k=>k.id==="shot-on-crossbar"),radius=fixture.radiusM,nearest=crossbar(a,c),direction=new Vector3(.68,-.73,0).normalize(),mid=new Vector3(0,2.031,1.6);
 let l=0,r=.25;for(let i=0;i<40;i++){const m=(l+r)/2;if(nearest(mid.clone().addScaledVector(direction,m)).distance<radius)l=m;else r=m;}
 const impact=mid.clone().addScaledVector(direction,(l+r)/2),hit=nearest(impact).point,anchor=a.anchors.find(x=>x.id==="crossbar-strike"),r0=a.rig.bones.find(x=>x.id==="ball-track");
 r0.joint.maxM=6.9;anchor.x=hit.z+2.58;anchor.y=hit.y-2.04;anchor.z=-hit.x;
 const nodes=[new Vector3(6,radius,1.6),impact,new Vector3(-.15,radius,1.6),new Vector3(-.65,radius,1.6),new Vector3(-.9,radius,1.6)];
 const round=x=>+x.toFixed(8),spin="ball-markings";const marks={id:spin,parent:"ball",title:{en:"Rotating football panels",de:"Rotierende Ballfelder"},surfaceOnly:true,x:0,y:0,angleDeg:0,lengthM:.11,joint:{type:"revolute",minDeg:-180,maxDeg:180}};
 a.rig.bones.push(marks);for(const rep of Object.values(a.representations))for(const s of rep.geometry.elevation??[])if(s.id==="ball-seams")s.bone=spin;
 const panelXY=[[0,.075],[.06,.04],[.04,-.035],[-.04,-.035],[-.06,.04]],vertices=[],triangles=[];
 for(const thickness of [.1105,.104]){
  const offset=vertices.length;vertices.push([0,.015,Math.sqrt(thickness**2-.015**2)]);
  for(let ring=1;ring<=4;ring++)for(const [x,y] of panelXY){const u=x*ring/4,v=.015+(y-.015)*ring/4;vertices.push([round(u),round(v),round(Math.sqrt(thickness**2-u*u-v*v))]);}
  const index=(r,j)=>r===0?offset:offset+1+5*(r-1)+j%5;
  for(let r=1;r<=4;r++)for(let j=0;j<5;j++){
   const faces=[[index(r-1,j),index(r,j+1),index(r,j)],...(r>1?[[index(r-1,j),index(r-1,j+1),index(r,j+1)]]:[])];
   triangles.push(...faces.map(f=>offset?f.reverse():f));
  }
 }
 for(let i=0;i<5;i++){const j=(i+1)%5;triangles.push([16+i,16+j,37+j],[16+i,37+j,37+i]);}
 a.volumes["50"].body.push({id:"printed-ball-panel",kind:"polyhedron",bone:spin,material:"football-pu",role:"texture",tone:.2,texture:true,vertices,triangles});
 const flight=(t,from,to,start,end)=>{const u=(t-from)/(to-from),p=start.clone().lerp(end,u);p.y+=.5*fixture.gravityMS2*(t-from)*(to-t);return p;};
 const key=(t,p,roll=0)=>({t:round(t),pose:t>=.24-1e-8&&t<=.25+1e-8?"in-use":"in-service",ease:"linear",bones:{"ball-track":{dx:round(p.x+.9)},ball:{dy:round(p.y-radius)},...(roll?{[spin]:{angleDeg:round(roll)}}:{})}});
 c.keys=[key(0,nodes[0])];
 for(const [i,[start,end]] of fixture.freeFlightS.entries()){
  const count=Math.ceil((end-start)/.006);for(let n=0;n<=count;n++){const t=start+(end-start)*n/count;c.keys.push(key(t,flight(t,start,end,nodes[i],nodes[i+1])));}
 }
 for(let n=1;n<=12;n++){const u=n/12,p=nodes[3].clone().lerp(nodes[4],2*u-u*u);c.keys.push(key(1.15+.45*u,p,(nodes[3].x-p.x)/radius*180/Math.PI));}
 const strikePose=a.poses.find(x=>x.id==="in-use");strikePose.bones["ball-track"].dx=round(impact.x+.9);strikePose.bones.ball.dy=round(impact.y-radius);for(const t of [c.description,strikePose.description]){t.en=t.en.replace("25 m/s","28 m/s");t.de=t.de.replace("25 m/s","28 m/s");}
 const load=c.tracks.find(x=>x.target==="load:ball-strike");load.keys=[{t:0,v:0},{t:.24,v:0},{t:.242,v:1},{t:.248,v:1},{t:.25,v:0},{t:1.6,v:0}];
 c.phases=[["kick",0,.02,"Kick","Abschuss"],["flight",.02,.24,"Flight to the crossbar","Flug zur Querlatte"],["strike",.24,.25,"Crossbar impact","Lattenkontakt"],["rebound",.25,.72,"Deflection into the goal","Ablenkung ins Tor"],["turf-impact",.72,.74,"First turf contact","Erster Bodenkontakt"],["bounce",.74,1.15,"Bounce in the goal mouth","Aufspringen im Torraum"],["roll",1.15,1.6,"Roll to rest","Ausrollen"]].map(([id,fromS,toS,en,de])=>({id,fromS,toS,title:{en,de},...(["flight","rebound","bounce"].includes(id)?{ballistic:true}:{})}));
 for(const [t,kind,en,de] of [[.02,"contact-off","Ball leaves the ground","Ball verlässt den Boden"],[.74,"contact-off","Ball rebounds from the turf","Ball springt vom Rasen ab"],[1.15,"contact-on","Ball lands and rolls","Ball setzt auf und rollt"]])c.events.push({t,kind,target:"ball-ground",title:{en,de}});
 c.events.sort((l,r)=>l.t-r.t);const issues=validateAsset(a);console.log("impact",impact.toArray(),"surface",hit.toArray(),issues.map(e=>[e.code,e.message.en]));if(issues.length)process.exit(1);
 if(process.argv.includes("--apply")){if(raw!==readFileSync(file,"utf8"))throw Error("Changed "+file);writeFileSync(file,JSON.stringify(doc,null,2)+(raw.endsWith("\n")?"\n":""));}
}
