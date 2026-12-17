import assert from "node:assert/strict";
import {join} from "node:path";
const dir=import.meta.dir;
const fixture=await Bun.file(join(dir,"deburring-machine-edge-chamfer.json")).json();
const literal=v=>Array.isArray(v)?"["+v.map(literal).join(",")+"]":typeof v==="boolean"?String(v):Number.isInteger(v)?v+".0":String(v);
const snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
const record=(type,fields)=>type+"{"+Object.entries(fields).map(([k,v])=>snake(k)+":"+literal(v)).join(",")+"}";
const move=(a,d)=>Array.isArray(a[0])?a.map(p=>move(p,d)):a.map((v,i)=>v+d[i]);
const law=fixture.cases.map(test=>{
    const d=test.shift??[0,0,0],material=test.material??fixture.material;
    const stock=move(test.stock??fixture.stock,d),datum=move(test.datum??fixture.datum,d);
    const setup={...fixture.fixture,...test.fixture};
    for(const k of ["support","travel"])setup[k]=move(setup[k],d);
    const side=test.side??fixture.side;
    assert(["MinX","MaxX","MinY","MaxY"].includes(side));
    const args=[literal(stock),material==="MildSteel","Side::"+side,literal(datum),record("Tool",{...fixture.tool,...test.tool}),record("Witness",setup),"&"+literal((test.occupied??[]).map(b=>move(b,d)))];
    const expected=test.reference;
    const proof=expected
        ?"let p=p.unwrap();assert!((p.removed-"+literal(expected.removed)+").abs()<4e-13);assert!((p.retained-"+literal(expected.retained)+").abs()<4e-13);assert!(p.seconds>0.0&&p.sections[0][0]!=p.sections[1][0]);let q=p.retained_section;let a:[f64;3]=std::array::from_fn(|i|q[1][i]-q[0][i]);let b:[f64;3]=std::array::from_fn(|i|q[2][i]-q[0][i]);let winding=(0..3).map(|i|(a[(i+1)%3]*b[(i+2)%3]-a[(i+2)%3]*b[(i+1)%3])*p.extrusion_axis[i]).sum::<f64>();assert!(winding>0.0);assert!((p.wheel_axis.into_iter().map(|x|x*x).sum::<f64>()-1.0).abs()<1e-12);"
        :"assert_eq!(p.unwrap_err(),"+JSON.stringify(test.expect)+");";
    return "#[test] fn "+test.id.replaceAll("-","_")+"(){let p=plan("+args.join(",")+");"+proof+"}";
});
const generated=join(dir,"🗑️generated"),source=join(generated,"edge-chamfer-law.rs"),binary=join(generated,"edge-chamfer-law"+(process.platform==="win32"?".exe":""));
await Bun.write(source,await Bun.file(join(dir,"deburring-machine-edge-chamfer.rs")).text()+"\n"+law.join("\n"));
const compiler=Bun.which("rustc");
assert(compiler);
const built=Bun.spawnSync([compiler,"--edition","2024","--test",source,"-o",binary],{stderr:"pipe"});
assert.equal(built.exitCode,0,built.stderr.toString());
const checked=Bun.spawnSync([binary],{stderr:"pipe",stdout:"pipe"});
assert.equal(checked.exitCode,0,checked.stdout.toString()+checked.stderr.toString());
console.log(checked.stdout.toString());
