import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/";
const paths=[root+"🦀️.rs",root+"🧩️component/🔣️.json",root+"🧩️component/🛂️.descriptor.semio"];
const [source,text,packed]=await Promise.all(paths.map((path,index)=>readFile(path,index===2?undefined:"utf8")));
const fixture=await Bun.file(import.meta.dir+"/biscuit-joiner-crescent.json").json();
const parsed=JSON.parse(text),payload=key=>parsed[key].topicContributions.find(row=>row.payload?.machinesJson).payload;
const before=payload("contributions").machinesJson;
assert.equal(before,payload("manifest").machinesJson);
const catalogue=JSON.parse(before);
const cap=catalogue.find(machine=>machine.id==="biscuitJoiner").capabilities.find(candidate=>candidate.id==="biscuitSlot");
assert.equal(cap.recipe.recipe,"slotCut");
const ranges={
    radius:["Blade radius","Blattradius",.025,.06,.0005],thickness:["Blade thickness","Blattdicke",.002,.008,.0005],
    depth:["Plunge depth","Eintauchtiefe",.006,.02,.0005],travel:["Available stroke","Verfügbarer Hub",.01,.035,.001],
    approach:["Approach clearance","Anfahrabstand",.002,.018,.001],edgeWeb:["End web","Randsteg",.002,.02,.001],
    bottomWeb:["Remaining face web","Reststeg an der Fläche",.003,.015,.001],guardWidth:["Guard width","Schutzhaubenbreite",.05,.14,.001],
    guardDepth:["Guard depth","Schutzhaubentiefe",.03,.10,.001],guardHeight:["Guard height","Schutzhaubenhöhe",.025,.07,.001],
    fenceWidth:["Fence width","Anschlagbreite",.05,.13,.001],fenceDepth:["Fence bearing","Anschlagauflage",.01,.04,.0005],
    fenceHeight:["Fence thickness","Anschlagdicke",.003,.016,.001],
};
const variants={radius:"bladeRadius",thickness:"bladeThickness",depth:"plungeDepth"};
const id=k=>variants[k]??k;
const fields=Object.keys(fixture.settings);
const params=fields.map(k=>{
    const [en,de,min,max,step]=ranges[k],value=fixture.settings[k];
    assert(value>=min&&value<=max);
    return {id:id(k),label:{en,de},value,unit:"length",min,max,step};
});
cap.parameters=params;
cap.recipe={recipe:"biscuitJoinerSlot",...Object.fromEntries(fields.map(k=>[k,id(k)]))};
const obsolete=cap.rules.filter(rule=>["left","right"].some(side=>rule[side]?.operand==="parameter"&&rule[side].id==="slotLength"));
cap.rules=cap.rules.filter(rule=>!obsolete.includes(rule));
for(const rule of cap.rules)for(const side of ["left","right"])if(rule[side]?.id==="slotWidth")rule[side].id="bladeThickness";
const once=(text,old,next)=>{assert.equal(text.split(old).length,2,old);return text.replace(old,()=>next);};
const start=source.indexOf('        machine("biscuitJoiner"'), end=source.indexOf('        machine("mortiser"',start);
assert(start>=0&&end>start);
const snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase()),quote=JSON.stringify,num=n=>Number.isInteger(n)?n+".0":String(n);
let entry=source.slice(start,end);
entry=once(entry,'MeasureRecipe::SlotCut { width: s("slotWidth"), length: s("slotLength"), depth: s("slotDepth") }','MeasureRecipe::BiscuitJoinerSlot { '+fields.map(k=>snake(k)+': s('+quote(id(k))+')').join(", ")+' }');
const declarations=params.map(p=>'length('+quote(p.id)+', ('+quote(p.label.en)+', '+quote(p.label.de)+'), '+[p.value,p.min,p.max,p.step].map(num).join(", ")+')');
const from=entry.indexOf('            vec![length("slotWidth"'),to=entry.indexOf('\n            [vec![error("minimumThickness"',from);
assert(from>=0&&to>from);
entry=entry.slice(0,from)+'            vec!['+declarations.join(", ")+"],"+entry.slice(to);
entry=once(entry,'], edge_clearance("slotLength", 0.5, 1.0)].concat(),','],');
entry=once(entry,'[vec![error("minimumThickness"','vec![error("minimumThickness"').replaceAll('param("slotWidth")','param("bladeThickness")');
const after=source.slice(0,start)+entry+source.slice(end);
const next=JSON.stringify(catalogue);
assert.equal(text.split(quote(before)).length,3);
const descriptor=text.replaceAll(quote(before),quote(next));
const pack=value=>{
    const payload=Buffer.from(value),prefix=[];
    let n=payload.length;
    while(n>=128){prefix.push(n%128+128);n=Math.floor(n/128);}
    return Buffer.concat([Buffer.from([...prefix,n]),payload]);
};
const old=pack(before),index=packed.indexOf(old);
assert(index>=0&&packed.indexOf(old,index+old.length)<0);
const bytes=Buffer.concat([packed.subarray(0,index),pack(next),packed.subarray(index+old.length)]);
const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
assert.equal(fmt.exitCode,0,fmt.stderr.toString());
export const plannedEdits=[[paths[0],source,after],[paths[1],text,descriptor],[paths[2],packed,bytes]];
console.log("Staged calibrated Biscuit Joiner definitions in Rust, JSON and packed catalogue.");
