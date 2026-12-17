import assert from "node:assert/strict";
import {recipe,tool,measure,snake,paramUnit,bounded} from "./deburring-machine-edge-chamfer-contract.mjs";
const base="✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/";
const paths=[base+"🦀️.rs",base+"🧩️component/🔣️.json",base+"🧩️component/🛂️.descriptor.semio"];
const prefix=globalThis.deburringEdgePrefix;
const [source,descriptor,packed]=await Promise.all(paths.map((path,i)=>prefix?.get(path)??(i===2?Bun.file(path).arrayBuffer().then(Buffer.from):Bun.file(path).text())));
const doc=JSON.parse(descriptor);
const payload=key=>doc[key].topicContributions.find(c=>c.payload?.machinesJson).payload;
const before=payload("manifest").machinesJson;
assert.equal(payload("contributions").machinesJson,before);
const machines=JSON.parse(before);
const cap=machines.find(m=>m.id==="deburringMachine").capabilities.find(c=>c.id==="chamferEdge");
assert.deepEqual(cap.recipe,{recipe:"slotCut",width:"chamferWidth",length:"edgeLength",depth:"chamferDepth"});
const existing=new Map(cap.parameters.map(p=>[p.id,p]));
const labels={
    faceRadius:["Abrasive face radius","Schleifscheibenradius"],
    faceThickness:["Abrasive wheel thickness","Schleifscheibendicke"],
    guardRadius:["Guard radius","Schutzhaubenradius"],
    guardSetback:["Guard setback","Schutzhaubenabstand"],
    guardDepth:["Guard depth","Schutzhaubentiefe"],
    entryClearance:["Entry clearance","Anfahrabstand"],
    minimumTilt:["Minimum head tilt","Minimale Kopfneigung"],
    maximumTilt:["Maximum head tilt","Maximale Kopfneigung"],
    feedSpeed:["Feed speed","Vorschubgeschwindigkeit"],
    spindleHz:["Spindle frequency","Spindelfrequenz"],
};
cap.parameters=tool.map(key=>{
    if(existing.has(key)){
        const parameter=existing.get(key);
        assert.equal(parameter.value,measure[key]);
        return parameter;
    }
    const [en,de]=labels[key],value=measure[key],limit=bounded[key]??{};
    return {id:key,label:{en,de},value,unit:paramUnit(key).toLowerCase(),
        min:limit.minimum??value*0.5,max:Math.min(limit.maximum??value*2,limit.exclusiveMaximum??Infinity),step:value/10};
});
cap.recipe=recipe;
const oldEn=cap.description.en,oldDe=cap.description.de;
cap.description={
    en:"Guides an inclined abrasive wheel along the full selected steel edge with a guarded, relieved fixture.",
    de:"Führt eine geneigte Schleifscheibe mit geschützter, freigestellter Auflage entlang der ausgewählten Stahlkante.",
};
const once=(text,anchor,replacement)=>{
    assert(anchor&&text.split(anchor).length===2,anchor);
    return text.replace(anchor,()=>replacement);
};
const json=JSON.stringify,number=n=>Number.isInteger(n)?n+".0":String(n);
const start=source.indexOf('            capability("chamferEdge"');
const end=source.indexOf('            capability("holeDeburr"',start);
assert(start>=0&&end>start);
let entry=source.slice(start,end);
entry=once(entry,'MeasureRecipe::SlotCut { width: s("chamferWidth"), length: s("edgeLength"), depth: s("chamferDepth") }',
    "MeasureRecipe::DeburringMachineEdgeChamfer { "+tool.map(k=>snake(k)+": s("+json(k)+")").join(", ")+" }");
entry=once(entry,oldEn,cap.description.en);
entry=once(entry,oldDe,cap.description.de);
const oldParams=entry.split("\n").find(x=>x.trimStart().startsWith('vec![length("chamferWidth"'));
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
console.log("Deburring Machine Edge Chamfer staged in Metal Rust, JSON and packed catalogue.");
