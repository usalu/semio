import assert from "node:assert/strict";import {mkdir,readFile,writeFile,rm} from "node:fs/promises";import {join} from "node:path";import {Vector2,ShapeUtils} from "three";
const f=JSON.parse(await readFile(join(import.meta.dir,"stud-welder-axial-contact.json"),"utf8"));
const num=v=>Number.isInteger(v)?v+".0":String(v),arr=v=>"["+v.map(x=>Array.isArray(x)?arr(x):num(x)).join(",")+"]",snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase()),fields=o=>Object.entries(o).map(([k,v])=>snake(k)+":"+(Array.isArray(v)?arr(v):num(v))).join(","),shift=(p,d)=>p.map((x,i)=>x+d[i]),move=(b,d)=>b.map(p=>shift(p,d));
let tests="";
for(const row of f.cases){
 const d=row.shift??[0,0,0],base={...f.base,...row.base},p=shift(row.datum??f.datum,d),s={...f.stud,...row.stud},w={...f.fusion,...row.fusion},m={...f.machine,...row.machine},h={...f.fixture,...row.fixture},occ=(row.occupied??[]).map(b=>move(b,d));
 tests+='{let r=plan('+arr(move(base.bounds,d))+','+(base.material==="MildSteel")+','+arr(p)+',Stud{'+fields(s)+'},Fusion{'+fields(w)+'},Tool{'+fields(m)+'},Hold{table:'+arr(move(h.table,d))+',clamp:'+arr(move(h.clamp,d))+',contact_confirmed:'+h.contactConfirmed+',clean_surface_confirmed:'+h.cleanSurfaceConfirmed+',clamp_confirmed:'+h.clampConfirmed+'},&'+arr(occ)+');';
 if(row.expect==="Ok"){
  const area=r=>Math.abs(ShapeUtils.area(Array.from({length:4096},(_,i)=>new Vector2(r*Math.cos(i*2*Math.PI/4096),r*Math.sin(i*2*Math.PI/4096)))));
  const fusion=area(w.radius)*(w.basePenetration+w.studPenetration),stud=area(s.radius)*s.length;
  tests+='let p=r.expect("'+row.id+'");assert!((p.fusion_volume-'+num(fusion)+').abs()<1e-12);assert!((p.stud_volume-'+num(stud)+').abs()<1e-12);assert_eq!(p.stud_bounds[0][2],'+num(p[2])+');assert_eq!(p.stud_tip_z,'+arr([p[2]+m.approach,p[2],p[2]+m.arcLift,p[2],p[2]])+');assert_eq!(p.tool_z,'+arr([p[2]+m.approach,p[2],p[2]+m.arcLift,p[2],p[2]+m.approach])+');';
 } else tests+='assert_eq!(r.unwrap_err(),Refusal::'+row.expect+',"'+row.id+'");';
 tests+='}\n';
}
tests+='{let bad=Stud{radius:f64::NAN,length:0.02};let f=Fusion{radius:0.004,base_penetration:0.002,stud_penetration:0.001,min_bottom_web:0.005,current_amps:900.0,duration_seconds:0.6};let m=Tool{'+fields(f.machine)+'};let h=Hold{table:'+arr(f.fixture.table)+',clamp:'+arr(f.fixture.clamp)+',contact_confirmed:true,clean_surface_confirmed:true,clamp_confirmed:true};assert_eq!(plan('+arr(f.base.bounds)+',true,'+arr(f.datum)+',bad,f,m,h,&[]).unwrap_err(),Refusal::Invalid);}\n';
const dir=join(import.meta.dir,"🗑️generated"),source=join(dir,"stud-law.rs"),bin=join(dir,"stud-law"+(process.platform==="win32"?".exe":""));
await mkdir(dir,{recursive:true});try{await writeFile(source,(await readFile(join(import.meta.dir,"stud-welder-axial-planner.rs"),"utf8"))+"\n#[test] fn neutral_stud_cases(){\n"+tests+"}\n");const rustc=process.argv[2]??"rustc",built=Bun.spawnSync([rustc,"--edition","2024","--test",source,"-o",bin],{stdout:"inherit",stderr:"inherit"});assert.equal(built.exitCode,0);const run=Bun.spawnSync([bin],{stdout:"inherit",stderr:"inherit"});assert.equal(run.exitCode,0)}finally{await rm(source,{force:true});await rm(bin,{force:true})}
console.log("Native stud welding: "+f.cases.length+" neutral cases plus NaN refusal.");
