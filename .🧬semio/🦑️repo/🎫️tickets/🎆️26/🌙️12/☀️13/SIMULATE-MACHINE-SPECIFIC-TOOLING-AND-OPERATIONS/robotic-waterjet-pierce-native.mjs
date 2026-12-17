import assert from "node:assert/strict";
import {join} from "node:path";
const dir=import.meta.dir;
const fixture=await Bun.file(join(dir,"robotic-waterjet-pierce.json")).json();
const literal=v=>Array.isArray(v)?"["+v.map(literal).join(",")+"]":typeof v==="boolean"?String(v):Number.isInteger(v)?v+".0":String(v);
const snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
const record=(type,fields)=>type+"{"+Object.entries(fields).map(([k,v])=>snake(k)+":"+literal(v)).join(",")+"}";
const move=(a,d)=>Array.isArray(a[0])?a.map(p=>move(p,d)):a.map((v,i)=>v+d[i]);
const law=fixture.cases.map(test=>{
    const d=test.shift??[0,0,0],material=test.material??fixture.material;
    const stock=move(test.stock??fixture.stock,d),datum=move(test.datum??fixture.datum,d);
    const setup={...fixture.setup,...test.setup};
    for(const k of ["bed","catcher","leftSupport","rightSupport"])setup[k]=move(setup[k],d);
    setup.waterLevel+=d[2];
    const args=[literal(stock),material==="MildSteel",literal(datum),literal(test.axis??fixture.axis),record("Nozzle",{...fixture.nozzle,...test.nozzle}),record("Witness",setup),"&"+literal((test.occupied??[]).map(b=>move(b,d)))];
    const expected=test.reference;
    const proof=expected
        ?"let p=p.unwrap();assert!((p.removed-"+literal(expected.volume)+").abs()<4e-14);assert!(p.centers[0][2]>p.centers[1][2]&&p.radii[0]>=p.radii[1]);assert_eq!(p.nozzle_path[0],p.nozzle_path[2]);assert!(p.nozzle_path[0][2]>p.nozzle_path[1][2]&&p.nozzle_path[1][2]>p.centers[0][2]);assert!(p.cycles[0].pressure<p.cycles[1].pressure&&p.cycles.iter().all(|c|c.seconds>0.0));assert!(p.discharge[0][2]<p.centers[1][2]);"
        :"assert_eq!(p.unwrap_err(),"+JSON.stringify(test.expect)+");";
    return "#[test] fn "+test.id.replaceAll("-","_")+"(){let p=plan("+args.join(",")+");"+proof+"}";
});
const generated=join(dir,"🗑️generated"),source=join(generated,"waterjet-pierce-law.rs"),binary=join(generated,"waterjet-pierce-law"+(process.platform==="win32"?".exe":""));
await Bun.write(source,await Bun.file(join(dir,"robotic-waterjet-pierce.rs")).text()+"\n"+law.join("\n"));
const compiler=Bun.which("rustc");
assert(compiler);
const built=Bun.spawnSync([compiler,"--edition","2024","--test",source,"-o",binary],{stderr:"pipe"});
assert.equal(built.exitCode,0,built.stderr.toString());
const checked=Bun.spawnSync([binary],{stderr:"pipe",stdout:"pipe"});
assert.equal(checked.exitCode,0,checked.stdout.toString()+checked.stderr.toString());
console.log(checked.stdout.toString());
