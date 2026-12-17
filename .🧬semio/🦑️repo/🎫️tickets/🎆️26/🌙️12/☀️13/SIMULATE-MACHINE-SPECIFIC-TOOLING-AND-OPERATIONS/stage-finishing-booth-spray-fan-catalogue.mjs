import assert from "node:assert/strict";
import {recipe, tool, arrays, measure, snake, paramUnit} from "./finishing-booth-spray-fan-contract.mjs";

const wood="✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/";
const paths=[wood+"🦀️.rs",wood+"🧩️component/🔣️.json",wood+"🧩️component/🛂️.descriptor.semio"];
const read=(path,index)=>globalThis.finishingSprayPrefix?.get(path) ??
    (index===2 ? Bun.file(path).arrayBuffer().then(Buffer.from) : Bun.file(path).text());
const [source,descriptor,packed]=await Promise.all(paths.map(read));
const doc=JSON.parse(descriptor);
const payload=key=>doc[key].topicContributions.find(c=>c.payload?.machinesJson).payload;
const before=payload("manifest").machinesJson;
assert.equal(payload("contributions").machinesJson,before);
const machines=JSON.parse(before);
const cap=machines.find(m=>m.id==="finishingBooth").capabilities.find(c=>c.id==="sprayFinish");
assert.deepEqual(cap.recipe,{recipe:"boxAttach",width:"sprayWidth",depth:"sprayDepth",height:"filmThickness"});
const old=new Map(cap.parameters.map(p=>[p.id,p]));
const installed={
    standoff:["Nozzle Standoff","Düsenabstand",.12,.28,.005],
    fanAngle:["Spray Fan Angle","Spritzfächerwinkel",.45,1.3,.01],
    fanDepth:["Fan Pattern Depth","Spritzfächertiefe",.01,.04,.001],
    overlap:["Minimum Fan Overlap","Mindestüberlappung",.01,.07,.005],
    bodySize:["Gun Body Size","Pistolengehäuseabmessung",.03,.22,.005],
    cupSize:["Paint Cup Size","Farbbecherabmessung",.04,.18,.005],
    gunSpeed:["Spray Pass Speed","Vorschubgeschwindigkeit",.2,.65,.025],
};
const axes=["X","Y","Z"];
cap.parameters=tool.flatMap(key=>(arrays[key]?measure[key]:[measure[key]]).map((value,index)=>{
    const id=arrays[key]?recipe[key][index]:recipe[key], current=old.get(id);
    if(current) {
        assert.equal(current.value,value,id);
        return key==="film"?{...current,max:.00025}:key==="surfaceGrit"?{...current,min:100}:current;
    }
    const [en,de,min,max,step]=installed[key];
    const suffix=arrays[key]?" "+axes[index]:"";
    return {id,label:{en:en+suffix,de:de+suffix},value,unit:paramUnit(key).toLowerCase(),min,max,step};
}));
cap.recipe=recipe;
const previousDescription=cap.description;
cap.description={
    en:"Sprays a masked timber surface with calibrated overlapping fan passes and a defined recoat interval.",
    de:"Spritzt eine abgedeckte Holzoberfläche in kalibrierten, überlappenden Fächerbahnen mit festgelegtem Überarbeitungsintervall.",
};
const json=JSON.stringify, float=n=>Number.isInteger(n)?n+".0":String(n);
function once(s,a,b) {
    assert(a);
    assert.equal(s.split(a).length,2,a);
    return s.replace(a,()=>b);
}
const start=source.indexOf('            capability("sprayFinish",',source.indexOf('machine("finishingBooth"'));
const end=source.indexOf('\n            capability("oilFinish",',start);
assert(start>=0&&end>start);
let entry=source.slice(start,end);
entry=once(entry,previousDescription.en,cap.description.en);
entry=once(entry,previousDescription.de,cap.description.de);
const reference=value=>"s("+json(value)+")";
const recipeFields=tool.map(k=>snake(k)+": "+(arrays[k]?"["+recipe[k].map(reference).join(", ")+"]":reference(recipe[k])));
entry=once(entry,'MeasureRecipe::BoxAttach { width: s("sprayWidth"), depth: s("sprayDepth"), height: s("filmThickness") }',
    "MeasureRecipe::FinishingBoothSprayFan { "+recipeFields.join(", ")+" }");
const declaration=entry.split("\n").find(l=>l.trimStart().startsWith('vec![length("sprayWidth"'));
assert(declaration);
const bindings=cap.parameters.map(p=>{
    const first=json(p.id)+", ("+json(p.label.en)+", "+json(p.label.de)+"), "+float(p.value);
    const rest=[p.min,p.max,p.step].map(float).join(", ");
    if(p.unit==="length")return "length("+first+", "+rest+")";
    const unit={duration:"Duration",count:"Count",angle:"Angle",speed:"Speed"}[p.unit];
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
const marker=wire(before), index=packed.indexOf(marker);
assert(index>=0&&packed.indexOf(marker,index+marker.length)<0);
const bytes=Buffer.concat([packed.subarray(0,index),wire(next),packed.subarray(index+marker.length)]);
const fmt=process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt");
assert(fmt);
const validated=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(rust),stdout:"ignore",stderr:"pipe"});
assert.equal(validated.exitCode,0,validated.stderr.toString());
export const plannedEdits=[[paths[0],source,rust],[paths[1],descriptor,after],[paths[2],packed,bytes]];
console.log("Finishing Booth spray fan staged in Wood source and both published descriptors.");
