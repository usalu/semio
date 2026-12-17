import assert from "node:assert/strict";
import {mkdir,readFile,writeFile,rm} from "node:fs/promises";
import {join} from "node:path";
const dir=import.meta.dir,f=JSON.parse(await readFile(join(dir,"cnc-router-peck-bore.json"),"utf8")),num=v=>Number.isInteger(v)?v+".0":String(v),arr=v=>"["+v.map(x=>Array.isArray(x)?arr(x):num(x)).join(",")+"]",move=(p,d)=>p.map((x,i)=>x+d[i]),box=(b,d)=>b.map(p=>move(p,d)),snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());let tests="";
for(const c of f.cases){
 const shift=c.shift??[0,0,0],d={...f.drill,...c.drill},m={...f.machine,...c.machine},h={...f.support,...c.support},datum=move(c.datum??f.datum,shift),cups=h.cups.map(p=>[p[0]+shift[0],p[1]+shift[1]]);
 const fields=obj=>Object.entries(obj).map(([k,v])=>snake(k)+":"+(Array.isArray(v)?arr(v):num(v))).join(",");
 const hold="Hold{bed:"+arr(box(h.bed,shift))+",cups:"+arr(cups)+",vacuum:"+h.vacuumConfirmed+",extraction:"+h.extractionConfirmed+"}";
 const occ=(c.occupied??[]).map(b=>box(b,shift));
 tests+='{let r=plan('+arr(box(c.stock??f.stock,shift))+','+((c.material??f.material)==="Timber")+','+arr(datum)+',Drill{'+fields(d)+'},Machine{'+fields(m)+'},'+hold+",&"+arr(occ)+");";
 if(c.expect==="Ok")tests+='let p=r.unwrap();let tip='+num(d.radius)+'/('+num(d.pointAngle)+'/2.0_f64).tan();let expected=std::f64::consts::PI*'+num(d.radius)+'_f64.powi(2)*('+num(d.depth)+'-2.0*tip/3.0);assert!((p.volume-expected).abs()<1e-16);assert_eq!(p.route.len(),'+String(1+2*Math.ceil(d.depth/d.peckDepth))+');assert!((p.tip_z-'+num(datum[2]-d.depth)+').abs()<1e-12);for(i,z)in p.route.iter().enumerate(){if i>0&&i%2==0{assert!(*z>'+num(datum[2])+')}}';
 else tests+='assert_eq!(r.unwrap_err(),"'+c.expect+'","'+c.id+'");';
 tests+='}\n';
}
const out=join(dir,"🗑️generated"),source=join(out,"cnc-peck-law.rs"),bin=join(out,"cnc-peck-law"+(process.platform==="win32"?".exe":""));
await mkdir(out,{recursive:true});try{await writeFile(source,(await readFile(join(dir,"cnc-router-peck-bore-planner.rs"),"utf8"))+"\n#[test] fn neutral_cases(){"+tests+"}");let r=Bun.spawnSync([process.argv[2]??"rustc","--edition","2024","--test",source,"-o",bin],{stdout:"inherit",stderr:"inherit"});assert.equal(r.exitCode,0);let q=Bun.spawnSync([bin],{stdout:"inherit",stderr:"inherit"});assert.equal(q.exitCode,0)}finally{await rm(source,{force:true});await rm(bin,{force:true})}
console.log("Native CNC peck planner: "+f.cases.length+" neutral cases passed.");
