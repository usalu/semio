import assert from "node:assert/strict";
import {Box3,ShapeUtils,Vector2,Vector3} from "three";
import {join} from "node:path";
const fixture=await Bun.file(join(import.meta.dir,"biscuit-joiner-crescent.json")).json();
const box=([lo,hi])=>new Box3(new Vector3(...lo),new Vector3(...hi));
const measure=(radius,depth,width)=>{
    const circle=Array.from({length:4096},(_,i)=>{
        const angle=i*2*Math.PI/4096;
        return new Vector2(radius*Math.cos(angle),depth-radius+radius*Math.sin(angle));
    });
    const section=[];
    for(const [i,p] of circle.entries()){
        const next=circle[(i+1)%circle.length];
        if(p.y>=0)section.push(p.clone());
        if((p.y>=0)!==(next.y>=0))section.push(p.clone().lerp(next,-p.y/(next.y-p.y)));
    }
    return Math.abs(ShapeUtils.area(section))*width;
};
function independent(row){
    const shift=new Vector3(...(row.shift??[0,0,0])),stock=box(fixture.stock).translate(shift);
    const top=stock.max.z,near=stock.min.y;
    const site=new Vector3(...(row.datum??fixture.datum)).add(shift);
    const s={...fixture.settings,...row.settings};
    if(s.depth>=s.radius)return ["Invalid",0];
    if(row.timber===false)return ["TimberRequired",0];
    const [x,y,z]=site.toArray();
    if(Math.abs(y-near)>1e-8*(stock.max.y-near))return ["Datum",0];
    const center=near+s.depth-s.radius;
    const rim=Math.sqrt(s.radius**2-(near-center)**2);
    const endClearance=Math.min(x-stock.min.x,stock.max.x-x);
    if(endClearance<rim+s.edgeWeb||endClearance*2<s.fenceWidth)return ["EdgeWeb",0];
    const verticalClearance=Math.min(z-stock.min.z,top-z);
    if(verticalClearance<s.thickness/2+s.bottomWeb||stock.max.y<near+s.depth+s.bottomWeb)return ["BodyWeb",0];
    if(s.depth+s.approach>s.travel||s.fenceDepth>stock.max.y-near||s.guardWidth<2*s.radius)return ["Travel",0];
    const extend=(a,b)=>box([a,b]);
    const swept=[
        extend([x-s.radius,near-s.approach-2*s.radius,z-s.thickness/2],[x+s.radius,near+s.depth,z+s.thickness/2]),
        extend([x-s.guardWidth/2,near-s.guardDepth,z-s.guardHeight/2],[x+s.guardWidth/2,near,z+s.guardHeight/2]),
        extend([x-s.fenceWidth/2,near,top],[x+s.fenceWidth/2,near+s.fenceDepth,top+s.fenceHeight]),
    ];
    if((row.obstacles??[]).some(f=>swept.some(part=>part.intersectsBox(box(f).translate(shift)))))return ["Obstruction",0];
    return ["Ok",measure(s.radius,s.depth,s.thickness)];
}
const commands=[];
const num=n=>Number.isInteger(n)?n+".0":String(n);
const fmt=array=>"["+array.map(value=>Array.isArray(value)?fmt(value):num(value)).join(",")+"]";
for(const row of fixture.cases){
    const [answer,volume]=independent(row);
    assert.equal(answer,row.expect,row.id);
    const move=point=>point.map((n,i)=>n+(row.shift??[0,0,0])[i]);
    const tool=Object.entries({...fixture.settings,...row.settings}).map(([name,value])=>name.replace(/[A-Z]/g,c=>"_"+c.toLowerCase())+":"+num(value));
    const stock=fmt(fixture.stock.map(move)),entry=fmt(move(row.datum??fixture.datum)),obstacles=fmt((row.obstacles??[]).map(bounds=>bounds.map(move)));
    const call="plan("+stock+","+entry+","+(row.timber??true)+",Tool{"+tool.join(",")+"},&"+obstacles+")";
    if(answer==="Ok")commands.push("{let cut="+call+".unwrap();assert_eq!(cut.axis,[0.0,0.0,1.0]);assert!((cut.volume-"+num(volume)+").abs()<1e-11);assert!(cut.cut[1]>cut.retract[1]&&cut.chord[0]<cut.chord[1]);}");
    else commands.push("assert_eq!("+call+".unwrap_err(),Refusal::"+answer+","+JSON.stringify(row.id)+");");
}
console.log("Passed "+fixture.cases.length+" neutral biscuit-joiner cases with Three.js clipped circles.");
if(!process.argv.includes("--native"))process.exit(0);
const src=join(import.meta.dir,"🗑️generated","biscuit-joiner-suite.rs"),out=join(import.meta.dir,"🗑️generated",process.platform==="win32"?"biscuit-joiner-suite.exe":"biscuit-joiner-suite");
await Bun.write(src,'#[path="../biscuit-joiner-crescent.rs"] mod tool;\nuse tool::*;\n#[test]\nfn neutral_cases(){\n'+commands.join("\n")+"\n}\n");
const build=Bun.spawnSync(["repo","tools","exec","--light","rustc","--","--edition","2024","--test",src,"-o",out],{stdout:"inherit",stderr:"inherit"});
assert.equal(build.exitCode,0);
const run=Bun.spawnSync([out],{stdout:"inherit",stderr:"inherit"});
assert.equal(run.exitCode,0);
console.log("Passed "+fixture.cases.length+" neutral biscuit-joiner cases in Rust.");
