import assert from "node:assert/strict";
import {recipe,tool,measure,snake,paramUnit,bounded} from "./robotic-waterjet-pierce-contract.mjs";
const base="✏️s/🔌️plugins/🏭️process/🧩️extensions/🤖️robotic/";
const paths=[base+"🦀️.rs",base+"🧩️component/🔣️.json",base+"🧩️component/🛂️.descriptor.semio"];
const prefix=globalThis.roboticWaterjetPrefix;
const [source,descriptor,packed]=await Promise.all(paths.map((path,i)=>prefix?.get(path)??(i===2?Bun.file(path).arrayBuffer().then(Buffer.from):Bun.file(path).text())));
const doc=JSON.parse(descriptor);
const payload=key=>doc[key].topicContributions.find(c=>c.payload?.machinesJson).payload;
const before=payload("manifest").machinesJson;
assert.equal(payload("contributions").machinesJson,before);
const machines=JSON.parse(before);
const cap=machines.find(m=>m.id==="waterjet").capabilities.find(c=>c.id==="pierce");
assert.deepEqual(cap.recipe,{recipe:"boreDrill",radius:"pierceRadius",depth:"pierceDepth"});
const existing=new Map(cap.parameters.map(p=>[p.id,p]));
const labels={exitRadius:["Exit radius (calibrated)","Austrittsradius (kalibriert)"],nozzleDiameter:["Nozzle diameter (assumed)","Düsendurchmesser (angenommen)"],standoff:["Standoff (assumed)","Düsenabstand (angenommen)"],maxStandoff:["Maximum standoff (assumed)","Maximaler Düsenabstand (angenommen)"],approach:["Approach (assumed)","Anfahrabstand (angenommen)"],bodyRadius:["Head radius (assumed)","Kopfradius (angenommen)"],bodyHeight:["Head height (assumed)","Kopfhöhe (angenommen)"],primePressure:["Prime pressure (calibrated)","Vordruck (kalibriert)"],piercePressure:["Pierce pressure (calibrated)","Einstechdruck (kalibriert)"],maxPressure:["Maximum pressure (assumed)","Maximaldruck (angenommen)"],primeSeconds:["Prime time (calibrated)","Vorzeit (kalibriert)"],pierceSeconds:["Pierce time (calibrated)","Einstechzeit (kalibriert)"],breakthroughRate:["Breakthrough rate (calibrated)","Durchdringungsrate (kalibriert)"],maxStationarySeconds:["Maximum stationary time (assumed)","Maximale Stillstandszeit (angenommen)"],catchClearance:["Catch clearance (assumed)","Fangabstand (angenommen)"],minWaterDepth:["Minimum water depth (assumed)","Mindestwassertiefe (angenommen)"]};
cap.parameters=tool.map(key=>{
    const id=recipe[key];if(existing.has(id)){
        const parameter=existing.get(id);
        assert.equal(parameter.value,measure[key]);
        return parameter;
    }
    const [en,de]=labels[key],value=measure[key],limit=bounded[key]??{};
    return {id,label:{en,de},value,unit:paramUnit(key).toLowerCase(),
        min:limit.minimum??value*0.5,max:Math.min(limit.maximum??value*2,limit.exclusiveMaximum??Infinity),step:value/10};
});
cap.recipe=recipe;
const oldEn=cap.description.en,oldDe=cap.description.de;
cap.description={
    en:"Pierces supported steel using calibrated two-stage abrasive pressure and a captured waterjet.",
    de:"Durchsticht abgestützten Stahl mit kalibriertem zweistufigem Abrasivdruck und aufgefangenem Wasserstrahl.",
};
const once=(text,anchor,replacement)=>{
    assert(anchor&&text.split(anchor).length===2,anchor);
    return text.replace(anchor,()=>replacement);
};
const json=JSON.stringify,number=n=>Number.isInteger(n)?n+".0":String(n);
const start=source.indexOf('            capability("pierce"');
const end=source.indexOf('        ]),',start);
assert(start>=0&&end>start);
let entry=source.slice(start,end);
entry=once(entry,'MeasureRecipe::BoreDrill { radius: s("pierceRadius"), depth: s("pierceDepth") }',
    "MeasureRecipe::RoboticWaterjetPierce { "+tool.map(k=>snake(k)+": s("+json(recipe[k])+")").join(", ")+" }");
entry=once(entry,oldEn,cap.description.en);
entry=once(entry,oldDe,cap.description.de);
const oldParams=entry.split("\n").find(x=>x.trimStart().startsWith('[vec![length("pierceRadius"'));
const nextParams=cap.parameters.map(p=>{
    const args=json(p.id)+", ("+json(p.label.en)+", "+json(p.label.de)+"), "+number(p.value);
    const range=[p.min,p.max,p.step].map(number).join(", ");
    return p.unit==="length"?"length("+args+", "+range+")":"parameter("+args+", ParameterUnit::"+paramUnit(p.id)+", "+range+")";
});
entry=once(entry,oldParams,"                vec!["+nextParams.join(", ")+"],");
const rust=source.slice(0,start)+entry+source.slice(end);
const next=json(machines);
assert.equal(descriptor.split(json(before)).length,3);
const after=descriptor.replaceAll(json(before),json(next));
function wire(value){
    const bytes=Buffer.from(value),prefix=[];
    for(let n=bytes.length;;n=Math.floor(n/128)){
        prefix.push(n%128+(n>=128?128:0));
        if(n<128)break;
    }
    return Buffer.concat([Buffer.from(prefix),bytes]);
}
const marker=wire(before),at=packed.indexOf(marker);
assert(at>=0&&packed.indexOf(marker,at+marker.length)<0);
const bytes=Buffer.concat([packed.subarray(0,at),wire(next),packed.subarray(at+marker.length)]);
const fmt=Bun.spawnSync([process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt"),"--edition","2024","--config","skip_children=true","--emit","stdout"],{
    stdin:Buffer.from(rust),stdout:"ignore",stderr:"pipe",
});
assert.equal(fmt.exitCode,0,fmt.stderr.toString());
export const plannedEdits=[[paths[0],source,rust],[paths[1],descriptor,after],[paths[2],packed,bytes]];
console.log("Deburring Machine Robotic Waterjet Pierce staged in Robotic Rust, JSON and packed catalogue.");
