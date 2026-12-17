import assert from "node:assert/strict";import {Vector2,Vector3,Box3,ShapeUtils} from "three";
const f=await Bun.file(import.meta.dir+"/stud-welder-axial-contact.json").json();
const shift=(p,d)=>p.map((x,i)=>x+d[i]),move=(b,d)=>b.map(p=>shift(p,d)),box=b=>new Box3(new Vector3(...b[0]),new Vector3(...b[1]));
const positive=x=>Number.isFinite(x)&&x>0,valid=b=>b.length===2&&b[0].every((v,i)=>Number.isFinite(v)&&Number.isFinite(b[1][i])&&v<b[1][i]);
function solve(row){
 const d=row.shift??[0,0,0],base={...f.base,...row.base},stock=move(base.bounds,d),p=shift(row.datum??f.datum,d),s={...f.stud,...row.stud},w={...f.fusion,...row.fusion},m={...f.machine,...row.machine},h={...f.fixture,...row.fixture},table=move(h.table,d),clamp=move(h.clamp,d),occ=(row.occupied??[]).map(x=>move(x,d));
 if(base.material!=="MildSteel")return "Material";
 if(![stock,table,clamp,...occ].every(valid)||![...p,...m.bodyOffset].every(Number.isFinite)||![...Object.values(s),...Object.values(w),m.minimumEdge,m.ferruleInner,m.ferruleOuter,m.ferruleHeight,m.approach,m.settle,m.arcLift,...m.bodySize,...m.ratedCurrent,...m.ratedDuration].every(positive)||m.ratedCurrent[0]>=m.ratedCurrent[1]||m.ratedDuration[0]>=m.ratedDuration[1])return "Invalid";
 const [lo,hi]=stock,[tl,th]=table,[cl,ch]=clamp;
 if(p[2]!==hi[2])return "Contact";
 const edge=Math.max(m.minimumEdge,s.radius,m.ferruleOuter);if([p[0]-lo[0],hi[0]-p[0],p[1]-lo[1],hi[1]-p[1]].some(v=>v<edge))return "Edge";
 if(!h.contactConfirmed||!h.cleanSurfaceConfirmed||!h.clampConfirmed)return "Witness";
 if(Math.abs(th[2]-lo[2])>1e-8||tl[0]>lo[0]||th[0]<hi[0]||tl[1]>lo[1]||th[1]<hi[1]||Math.abs(cl[2]-hi[2])>1e-8||ch[0]<=lo[0]||cl[0]>=hi[0]||ch[1]<=lo[1]||cl[1]>=hi[1])return "Support";
 if(w.radius>s.radius||w.basePenetration+w.minBottomWeb>=hi[2]-lo[2]||w.studPenetration>=s.length)return "Fusion";
 if(w.currentAmps<m.ratedCurrent[0]||w.currentAmps>m.ratedCurrent[1]||w.durationSeconds<m.ratedDuration[0]||w.durationSeconds>m.ratedDuration[1])return "Calibration";
 if(m.ferruleInner<=s.radius||m.ferruleOuter<=m.ferruleInner||m.arcLift>m.approach||m.settle!==m.arcLift)return "Tool";
 const stud=[[p[0]-s.radius,p[1]-s.radius,p[2]],[p[0]+s.radius,p[1]+s.radius,p[2]+s.length]],ferrule=[[p[0]-m.ferruleOuter,p[1]-m.ferruleOuter,p[2]],[p[0]+m.ferruleOuter,p[1]+m.ferruleOuter,p[2]+m.ferruleHeight+m.approach]];
 const body=[p.map((x,i)=>x+m.bodyOffset[i]-m.bodySize[i]/2),p.map((x,i)=>x+m.bodyOffset[i]+m.bodySize[i]/2+(i===2?m.approach:0))],bodyContact=[body[0],[body[1][0],body[1][1],body[1][2]-m.approach]],ferruleContact=[ferrule[0],[ferrule[1][0],ferrule[1][1],p[2]+m.ferruleHeight]];
 const studSweep=[stud[0],[stud[1][0],stud[1][1],stud[1][2]+m.approach]];
 if(![studSweep,ferrule,body].every(valid)||bodyContact[0][2]<=p[2]||!box(bodyContact).intersectsBox(box(ferruleContact))||p[2]+s.length<bodyContact[0][2]||p[2]+s.length>bodyContact[1][2]||p[0]-s.radius<bodyContact[0][0]||p[0]+s.radius>bodyContact[1][0]||p[1]-s.radius<bodyContact[0][1]||p[1]+s.radius>bodyContact[1][1])return "Tool";
 if(box(ferrule).intersectsBox(box(clamp))||box(body).intersectsBox(box(clamp))||occ.some(o=>[stock,studSweep,ferrule,body].some(b=>box(o).intersectsBox(box(b)))))return "Obstruction";
 const area=r=>Math.abs(ShapeUtils.area(Array.from({length:4096},(_,i)=>new Vector2(r*Math.cos(i*2*Math.PI/4096),r*Math.sin(i*2*Math.PI/4096)))));
 const fusionVolume=area(w.radius)*(w.basePenetration+w.studPenetration),studVolume=area(s.radius)*s.length;
 assert(Math.abs(fusionVolume-Math.PI*w.radius**2*(w.basePenetration+w.studPenetration))<1e-6*fusionVolume);
 assert(Math.abs(studVolume-Math.PI*s.radius**2*s.length)<1e-6*studVolume);
 assert.equal(stud[0][2],hi[2]);return "Ok";
}
for(const row of f.cases)assert.equal(solve(row),row.expect,row.id);
console.log("Stud welding: "+f.cases.length+" independent Three.js cases.");
