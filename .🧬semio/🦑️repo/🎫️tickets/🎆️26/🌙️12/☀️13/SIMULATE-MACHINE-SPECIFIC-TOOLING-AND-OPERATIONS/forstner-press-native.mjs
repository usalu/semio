import assert from "node:assert/strict";
import {join} from "node:path";
const fixture = await Bun.file(join(import.meta.dir,"forstner-press-contract.json")).json();
const native = join(import.meta.dir,"🗑️generated","forstner-press-suite.rs");
const binary = join(import.meta.dir,"🗑️generated",process.platform==="win32"?"forstner-press-suite.exe":"forstner-press-suite");
const num = n=>Number.isInteger(n)?n+".0":String(n);
const array = v=>"["+v.map(num).join(",")+"]";
const bounds = v=>"Bounds{min:"+array(v[0])+",max:"+array(v[1])+"}";
const snake = k=>k.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
const cases = fixture.cases.map(row=>{
    const translation=row.shift??[0,0,0], move=v=>v.map((n,i)=>n+translation[i]);
    const dims=(row.dimensions??fixture.stock).map(move);
    const settings=Object.entries({...fixture.settings,...row.settings}).map(([k,v])=>snake(k)+":"+num(v)).join(",");
    const obstacles=(row.obstacles??[]).map(b=>bounds(b.map(move))).join(",");
    const invocation="plan("+bounds(dims)+","+array(move(row.datum??fixture.datum))+","+(row.timber??true)+",Profile{"+settings+"},&["+obstacles+"])";
    if(row.expect!=="Ok") return "assert_eq!("+invocation+".unwrap_err(),Refusal::"+row.expect+","+JSON.stringify(row.id)+");";
    const {floor,point,chuck,volume}=fixture.nominal, z=translation[2];
    return "{let v="+invocation+".unwrap();assert_eq!(v.bore.axis,"+array(move(row.datum??fixture.datum).slice(0,2))+");"+
        "close(v.bore.bottom,"+num(floor+z)+");close(v.spur.bottom,"+num(point+z)+");close(v.chuck.bottom,"+num(chuck+z)+");close(v.volume,"+num(volume)+");"+
        "assert!(v.swept[2].top>v.chuck.top&&v.swept[1].top>v.spur.top);}";
});
await Bun.write(native,'#[path="../forstner-press-planner.rs"] mod tool;\nuse tool::*;\nfn close(a:f64,b:f64){assert!((a-b).abs()<1e-12,"{a} {b}");}\n#[test]\nfn neutral_cases(){\n'+cases.join("\n")+"\n}\n");
const compile=Bun.spawnSync(["repo","tools","exec","--light","rustc","--","--edition","2024","--test",native,"-o",binary],{stdout:"inherit",stderr:"inherit"});
assert.equal(compile.exitCode,0);
const run=Bun.spawnSync([binary],{stdout:"inherit",stderr:"inherit"});
assert.equal(run.exitCode,0);
console.log("Passed "+cases.length+" neutral Forstner cases in Rust.");
