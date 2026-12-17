import assert from "node:assert/strict";
import {join} from "node:path";
const dir=import.meta.dir;
const fixture=await Bun.file(join(dir,"milling-machine-face-mill.json")).json();
const literal=v=>Array.isArray(v)?"["+v.map(literal).join(",")+"]":typeof v==="boolean"?String(v):Number.isInteger(v)?v+".0":String(v);
const snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
const record=(type,fields)=>type+"{"+Object.entries(fields).map(([k,v])=>snake(k)+":"+literal(v)).join(",")+"}";
const move=(a,d)=>Array.isArray(a[0])?a.map(p=>move(p,d)):a.map((v,i)=>v+d[i]);
const law=fixture.cases.map(test=>{
    const offset=test.shift??[0,0,0],material=test.material??fixture.material;
    const b=move(test.stock??fixture.stock,offset),datum=move(test.datum??fixture.datum,offset);
    const setup={...fixture.setup,...test.setup};
    for(const k of ["table","support","spindleTravel","jaws"])setup[k]=move(setup[k],offset);
    const settings=record("Settings",{...fixture.settings,...test.settings});
    const declaration="    let observed=plan("+literal(b)+",Material::"+(["MildSteel","Aluminum"].includes(material)?material:"Unsupported")+","+literal(datum)+","+settings+","+record("Witness",setup)+",&"+literal((test.occupied??[]).map(b=>move(b,offset)))+");";
    const e=test.reference;
    const expectations=e?[
        "let observed=observed.unwrap();",
        "assert_eq!(observed.lanes,"+e.lanes+");",
        "assert_eq!(observed.pass_depths.len(),"+e.levels+");",
        "assert!((observed.volume_removed-"+literal(e.volumeRemoved)+").abs()<4e-13);",
        "assert!((observed.volume_retained-"+literal(e.volumeRetained)+").abs()<4e-13);",
        "assert_eq!(observed.motions.iter().filter(|m|m.movement==Movement::FacePass).count(),observed.lanes*observed.pass_depths.len());",
        "assert!(observed.motions.windows(2).all(|p|p[0].to==p[1].from));",
        "assert!(observed.seconds>0.0);",
    ].map(line=>"    "+line).join("\n"):"    assert_eq!(observed.unwrap_err(),"+JSON.stringify(test.expect)+");";
    return "#[test] fn "+test.id.replaceAll("-","_")+"(){\n"+declaration+"\n"+expectations+"\n}";
});
const generated=join(dir,"🗑️generated"),source=join(generated,"face-mill-law.rs"),binary=join(generated,"face-mill-law"+(process.platform==="win32"?".exe":""));
await Bun.write(source,await Bun.file(join(dir,"milling-machine-face-mill.rs")).text()+"\n"+law.join("\n"));
const compiler=Bun.which("rustc");
assert(compiler);
const built=Bun.spawnSync([compiler,"--edition","2024","--test",source,"-o",binary],{stderr:"pipe"});
assert.equal(built.exitCode,0,built.stderr.toString());
const checked=Bun.spawnSync([binary],{stderr:"pipe",stdout:"pipe"});
assert.equal(checked.exitCode,0,checked.stdout.toString()+checked.stderr.toString());
console.log(checked.stdout.toString());
