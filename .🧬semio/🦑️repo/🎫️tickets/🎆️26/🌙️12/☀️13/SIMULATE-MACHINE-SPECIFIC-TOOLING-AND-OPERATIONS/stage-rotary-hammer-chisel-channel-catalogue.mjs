import assert from "node:assert/strict";
import {recipe, tool, settings, arrays, snake} from "./rotary-hammer-chisel-channel-contract.mjs";
const root="✏️s/🔌️plugins/🏭️process/🧩️extensions/🧱️concrete/";
const paths=[root+"🦀️.rs",root+"🧩️component/🔣️.json",root+"🧩️component/🛂️.descriptor.semio"];
const read=(path,index)=>globalThis.rotaryChiselPrefix?.get(path) ??
    (index===2 ? Bun.file(path).arrayBuffer().then(Buffer.from) : Bun.file(path).text());
const [source,descriptor,packed]=await Promise.all(paths.map(read));
const doc=JSON.parse(descriptor);
const payload=key=>doc[key].topicContributions.find(c=>c.payload?.machinesJson).payload;
const before=payload("manifest").machinesJson;
assert.equal(payload("contributions").machinesJson,before);
const machines=JSON.parse(before);
const cap=machines.find(m=>m.id==="rotaryHammer").capabilities.find(c=>c.id==="chiselChannel");
assert.deepEqual(cap.recipe,{recipe:"slotCut",width:"slotWidth",length:"slotLength",depth:"slotDepth"});
const labels={bladeThickness:["Blade thickness (assumed)","Meißeldicke (angenommen)"],wedgeHeight:["Wedge height (assumed)","Keilhöhe (angenommen)"],shankRadius:["Shank radius (assumed)","Schaft radius (angenommen)"],usableLength:["Usable length (assumed)","Nutzlänge (angenommen)"],maxStrikeDepth:["Maximum strike layer (assumed)","Maximale Schichttiefe (angenommen)"],strikePitch:["Strike spacing (assumed)","Schlagabstand (angenommen)"],feedTravel:["Feed travel (assumed)","Vorschubweg (angenommen)"],minimumWeb:["Remaining web (assumed)","Reststeg (angenommen)"],minimumEdge:["Minimum edge (assumed)","Mindestrand (angenommen)"],approach:["Retraction (assumed)","Rückzug (angenommen)"],guardRadius:["Guard radius (assumed)","Schutzradius (angenommen)"],guardHeight:["Guard height (assumed)","Schutzhöhe (angenommen)"],bodySize:["Body size (assumed)","Gehäusegröße (angenommen)"],bodyOffset:["Body offset (assumed)","Gehäuseversatz (angenommen)"]};
const original=new Map(cap.parameters.map(p=>[p.id,p]));
const axes=["X","Y","Z"];
cap.parameters=tool.flatMap(key=>(arrays[key]?settings[key]:[settings[key]]).map((value,index)=>{
    const id=arrays[key]?recipe[key][index]:recipe[key], existing=original.get(id);
    if(existing){assert.equal(value,existing.value,id);return existing;}
    const suffix=arrays[key]?" "+axes[index]:"";
    const [en,de]=labels[key].map(text=>text+suffix);
    let [min,max,step]=[value/4,value*2,0.0005];
    if(key==="bodyOffset")[min,max,step]=[-0.2,0.3,0.001];
    if(key==="maxStrikeDepth")[min,max,step]=[0.0001,0.005,0.0001];
    return {id,label:{en,de},value,unit:"length",min,max,step};
}));
cap.recipe=recipe;
const prior=cap.description;
cap.description={en:"Models a calibrated flat-chisel channel on supported cured concrete.",de:"Modelliert einen kalibrierten Flachmeißelschlitz in abgestütztem ausgehärtetem Beton."};
const json=JSON.stringify, float=n=>Number.isInteger(n)?n+".0":String(n);
function once(s,a,b) {
    assert(a);
    assert.equal(s.split(a).length,2,a);
    return s.replace(a,()=>b);
}
const start=source.indexOf('capability("chiselChannel"');
const end=source.indexOf('\n        ]),',start);
assert(start>=0&&end>start);
let entry=source.slice(start,end);
entry=once(entry,prior.en,cap.description.en);
entry=once(entry,prior.de,cap.description.de);
const reference=value=>"s("+json(value)+")";
const recipeFields=tool.map(k=>snake(k)+": "+(arrays[k]?"["+recipe[k].map(reference).join(", ")+"]":reference(recipe[k])));
entry=once(entry,'MeasureRecipe::SlotCut { width: s("slotWidth"), length: s("slotLength"), depth: s("slotDepth") }',"MeasureRecipe::RotaryHammerChiselChannel { "+recipeFields.join(", ")+" }");
const declaration=entry.split("\n").find(l=>l.trimStart().startsWith('vec![length("slotWidth"'));
assert(declaration);
const bindings=cap.parameters.map(p=>"length("+json(p.id)+", ("+json(p.label.en)+", "+json(p.label.de)+"), "+[p.value,p.min,p.max,p.step].map(float).join(", ")+")");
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
console.log("Rotary chisel staged in Concrete source, JSON and packed catalogue.");
