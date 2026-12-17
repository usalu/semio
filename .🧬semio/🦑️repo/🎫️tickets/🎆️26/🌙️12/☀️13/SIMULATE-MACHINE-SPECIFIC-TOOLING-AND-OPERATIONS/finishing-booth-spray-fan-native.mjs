import assert from "node:assert/strict";
import {join} from "node:path";
const dir=import.meta.dir;
const sample=await Bun.file(join(dir,"finishing-booth-spray-fan.json")).json();
const number=v=>Number.isInteger(v)?v+".0":String(v);
const array=v=>"["+v.map(x=>Array.isArray(x)?array(x):number(x)).join(",")+"]";
const snake=k=>k.replace(/[A-Z]/g,x=>"_"+x.toLowerCase());
const build=(type,fields)=>type+"{"+Object.entries(fields).map(([k,v])=>snake(k)+":"+(typeof v==="boolean"?String(v):Array.isArray(v)?array(v):number(v))).join(",")+"}";
const shift=(p,d)=>p.map((x,i)=>x+d[i]);
const move=(b,d)=>b.map(p=>shift(p,d));
const cases=sample.cases.map(row=>{
  const d=row.shift??[0,0,0],stock=move(row.stock??sample.stock,d),datum=shift(row.datum??sample.datum,d);
  const setup={...sample.setup,...row.setup};
  for(const key of ["support","booth"])setup[key]=move(setup[key],d);
  const settings=build("Settings",{...sample.settings,...row.settings});
  const args=[array(stock),(row.material??sample.material)==="Timber",array(datum),settings,build("Setup",setup),"&"+array((row.occupied??[]).map(b=>move(b,d)))];
  const checked=row.expect==="Ok"?"let result=result.unwrap();assert_eq!(result.gun_lanes.len(),"+row.reference.lanes+");"+
     ["area","filmVolume","fanWidth"].map(k=>"assert!((result."+snake(k)+"-"+number(row.reference[k])+").abs()<1e-10);").join("")+
     "assert!(result.active_seconds>0.0 && result.gun_lanes.iter().all(|[a,b]|a[2]==b[2]&&a[2]>result.stock[1][2]));"
     :"assert_eq!(result.unwrap_err(),"+JSON.stringify(row.expect)+");";
  return "#[test] fn "+row.id.replaceAll("-","_")+"(){let result=plan("+args.join(",")+");"+checked+"}";
});
for(const row of sample.coverage.cases) {
  const d=row.shift??[0,0,0];
  const coats=row.prior.map(({bounds,recoat})=>"SprayCoverage{film_bounds:"+array(bounds)+",area:0.01,film_volume:0.000001,recoat_after:"+number(recoat)+"}.translated("+array(d)+")");
  cases.push("#[test] fn prior_"+row.id.replaceAll("-","_")+"(){assert_eq!(recoat_allowed("+array(move(sample.coverage.filmBounds,d))+","+number(row.elapsed)+",&["+coats.join(",")+"]).is_ok(),"+row.ok+");}");
}
const generated=join(dir,"🗑️generated"),source=join(generated,"spray-fan-law.rs"),binary=join(generated,"spray-fan-law"+(process.platform==="win32"?".exe":""));
await Bun.write(source,await Bun.file(join(dir,"finishing-booth-spray-fan.rs")).text()+"\n"+cases.join("\n"));
const rust=Bun.which("rustc");
assert(rust);
const built=Bun.spawnSync([rust,"--edition","2024","--test",source,"-o",binary],{stderr:"pipe"});
assert.equal(built.exitCode,0,built.stderr.toString());
const checked=Bun.spawnSync([binary],{stderr:"pipe",stdout:"pipe"});
assert.equal(checked.exitCode,0,checked.stdout.toString()+checked.stderr.toString());
console.log(checked.stdout.toString());
