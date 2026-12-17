import assert from "node:assert/strict";
import {recipe, tool, measure, snake} from "./finishing-booth-oil-wipe-plane-contract.mjs";

const wood="✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/";
const paths=[wood+"🦀️.rs",wood+"🧩️component/🔣️.json",wood+"🧩️component/🛂️.descriptor.semio"];
const read=(path,index)=>globalThis.finishingOilPrefix?.get(path) ??
    (index===2 ? Bun.file(path).arrayBuffer().then(Buffer.from) : Bun.file(path).text());
const [source,descriptor,packed]=await Promise.all(paths.map(read));
const doc=JSON.parse(descriptor);
const payload=key=>doc[key].topicContributions.find(c=>c.payload?.machinesJson).payload;
const before=payload("manifest").machinesJson;
assert.equal(payload("contributions").machinesJson,before);
const machines=JSON.parse(before);
const cap=machines.find(m=>m.id==="finishingBooth").capabilities.find(c=>c.id==="oilFinish");
assert.deepEqual(cap.recipe,{recipe:"boxAttach",width:"oilWidth",depth:"oilDepth",height:"oilFilm"});
const id=k=>({width:"oilWidth",depth:"oilDepth",film:"oilFilm"})[k]??k;
const old=new Map(cap.parameters.map(p=>[p.id,p]));
const installed={
    padWidth:["Pad Width","Padbreite",0.06,0.15,0.005],
    padLength:["Pad Length","Padlänge",0.035,0.09,0.005],
    overlap:["Minimum Stroke Overlap","Mindestüberlappung",0.005,0.04,0.005],
    headHeight:["Pad Head Height","Padkopf-Höhe",0.07,0.16,0.005],
};
cap.parameters=tool.map(key=>{
    const current=old.get(id(key));
    if(current) {
        assert.equal(current.value,measure[key]);
        return key==="wipeTime"?{...current,max:1200}:current;
    }
    const [en,de,min,max,step]=installed[key];
    return {id:id(key),label:{en,de},value:measure[key],unit:"length",min,max,step};
});
cap.recipe={recipe:recipe.recipe,...Object.fromEntries(tool.map(k=>[k,id(k)]))};
const previousDescription=cap.description;
cap.description={
    en:"Applies oil with overlapping pad strokes and wipes away the excess after the selected interval.",
    de:"Trägt Öl in überlappenden Padbahnen auf und wischt den Überschuss nach der eingestellten Zeit ab.",
};
const json=JSON.stringify, float=n=>Number.isInteger(n)?n+".0":String(n);
function once(s,a,b) {
    assert(a);
    assert.equal(s.split(a).length,2,a);
    return s.replace(a,()=>b);
}
const start=source.indexOf('            capability("oilFinish",',source.indexOf('machine("finishingBooth"'));
const end=source.indexOf('\n        ]),',start);
assert(start>=0&&end>start);
let entry=source.slice(start,end);
entry=once(entry,previousDescription.en,cap.description.en);
entry=once(entry,previousDescription.de,cap.description.de);
entry=once(entry,'MeasureRecipe::BoxAttach { width: s("oilWidth"), depth: s("oilDepth"), height: s("oilFilm") }',
    "MeasureRecipe::FinishingBoothOilWipe { "+tool.map(k=>snake(k)+": s("+json(id(k))+")").join(", ")+" }");
const declaration=entry.split("\n").find(l=>l.trimStart().startsWith('vec![length("oilWidth"'));
assert(declaration);
const bindings=cap.parameters.map(p=>{
    const first=json(p.id)+", ("+json(p.label.en)+", "+json(p.label.de)+"), "+float(p.value);
    const rest=[p.min,p.max,p.step].map(float).join(", ");
    if(p.unit==="length")return "length("+first+", "+rest+")";
    const unit={duration:"Duration",count:"Count"}[p.unit];
    assert(unit);
    return "parameter("+first+", ParameterUnit::"+unit+", "+rest+")";
});
entry=once(entry,declaration,"                vec!["+bindings.join(", ")+"],");
const rust=source.slice(0,start)+entry+source.slice(end);
const next=json(machines);
assert.equal(descriptor.split(json(before)).length,3);
const after=descriptor.replaceAll(json(before),json(next));
function wire(value) {
    const bytes=Buffer.from(value), length=[];
    for(let n=bytes.length;;n=Math.floor(n/128)) {
        length.push(n%128+(n>=128?128:0));
        if(n<128)break;
    }
    return Buffer.concat([Buffer.from(length),bytes]);
}
const original=wire(before), index=packed.indexOf(original);
assert(index>=0&&packed.indexOf(original,index+original.length)<0);
const bytes=Buffer.concat([packed.subarray(0,index),wire(next),packed.subarray(index+original.length)]);
const fmt=process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt");
assert(fmt,"Resolve pinned rustfmt with repo tools exec --light rustup first.");
const validated=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],
    {stdin:Buffer.from(rust),stdout:"ignore",stderr:"pipe"});
assert.equal(validated.exitCode,0,validated.stderr.toString());
export const plannedEdits=[[paths[0],source,rust],[paths[1],descriptor,after],[paths[2],packed,bytes]];
console.log("Finishing Booth Oil Finish staged in Wood source and both published descriptors.");
