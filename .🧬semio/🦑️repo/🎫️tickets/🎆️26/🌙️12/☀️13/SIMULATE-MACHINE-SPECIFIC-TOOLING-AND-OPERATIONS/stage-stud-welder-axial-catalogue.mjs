import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {tool,settings,recipe,term,paramUnit,snake} from "./stud-welder-axial-contract.mjs";

const root="✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/";
const paths=[root+"🦀️.rs",root+"🧩️component/🔣️.json",root+"🧩️component/🛂️.descriptor.semio"];
const prefix=globalThis.studWelderPrefix;
const [source,text,packed]=await Promise.all(paths.map((path,i)=>prefix?.get(path)??readFile(path,i===2?undefined:"utf8")));
const doc=JSON.parse(text);
const payload=key=>doc[key].topicContributions.find(entry=>entry.payload?.machinesJson).payload;
const before=payload("contributions").machinesJson;
assert.equal(before,payload("manifest").machinesJson);
const catalogue=JSON.parse(before);
const machine=catalogue.find(x=>x.id==="studWelder");
const cap=machine.capabilities.find(x=>x.id==="stud");
assert.equal(cap.recipe.recipe,"cylinderAttach");

const labels={
    radius:["Stud radius","Bolzenradius"],length:["Stud length","Bolzenlänge"],fusionRadius:["Fusion witness radius","Radius des Fügebereichs"],
    basePenetration:["Fusion witness into base","Fügebereich im Grundmaterial"],studPenetration:["Fusion witness into stud","Fügebereich im Bolzen"],
    minBottomWeb:["Minimum remaining base web","Verbleibende Mindestbodendicke"],currentAmps:["Weld current","Schweißstrom"],
    durationSeconds:["Arc duration","Lichtbogendauer"],ratedCurrent:["Rated current","Nennstrom"],ratedDuration:["Rated arc duration","Nennlichtbogendauer"],
    minimumEdge:["Minimum edge distance","Mindestrandabstand"],ferruleInner:["Ferrule inner radius","Innenradius des Keramikrings"],
    ferruleOuter:["Ferrule outer radius","Außenradius des Keramikrings"],ferruleHeight:["Ferrule height","Höhe des Keramikrings"],
    approach:["Approach clearance","Anfahrfreiraum"],arcLift:["Arc lift","Lichtbogenhub"],settle:["Recontact stroke","Wiederanpresshub"],
    bodySize:["Gun body size","Abmessungen der Schweißpistole"],bodyOffset:["Gun body offset","Versatz der Schweißpistole"],
};
const existing=new Map(cap.parameters.map(p=>[p.id,p]));
const params=tool.flatMap(key=>{
    const v=settings[key],unit=paramUnit(key);
    return (Array.isArray(v)?v:[v]).map((value,i)=>{
        const id=term(key,i);
        if(existing.has(id)){const p=existing.get(id);assert.equal(p.value,value);return p;}
        const suffix=Array.isArray(v)?v.length===2?[" min."," max."][i]:[" X"," Y"," Z"][i]:"";
        const [en,de]=labels[key];
        const range=unit==="ElectricCurrent"?[100.0,2000.0,1.0]:
            unit==="Duration"?[0.01,2.0,0.01]:
            key==="bodyOffset"?[-0.1,0.3,0.0001]:[0.0001,Math.max(value*2.0,0.015),0.0001];
        return {id,label:{en:en+suffix+" (assumed)",de:de+suffix+" (angenommen)"},value,
            unit:unit[0].toLowerCase()+unit.slice(1),min:range[0],max:range[1],step:range[2]};
    });
});
assert.equal(new Set(params.map(p=>p.id)).size,params.length);
cap.parameters=params;
cap.recipe=recipe;
const descriptions={
    machine:{en:"Drawn-arc gun for placing and joining smooth steel studs.",de:"Hubzündungs-Schweißpistole für glatte Stahlbolzen."},
    capability:{en:"Places a smooth stud on witnessed mild steel through the calibrated contact, lift and recontact cycle.",de:"Setzt einen glatten Bolzen mit geprüftem Kontakt, Hub und Wiederanpressen auf Baustahl."},
};
const description=cap.description, machineDescription=machine.description;
cap.description=descriptions.capability;
machine.description=descriptions.machine;
cap.rules=cap.rules.filter(rule=>rule.id!=="baseThicknessRecommended");
const baseRule=cap.rules.find(rule=>rule.id==="baseThickness");
const oldBaseRule=baseRule.message;
baseRule.left={operand:"stock",quantity:"height"};
baseRule.message={en:"The base is too thin for the modeled stud engagement.",de:"Das Grundmaterial ist für den modellierten Bolzeneingriff zu dünn."};

const quote=JSON.stringify;
const num=value=>Number.isInteger(value)?value+".0":String(value);
function once(s,anchor,value){
    assert(anchor);
    assert.equal(s.split(anchor).length,2,anchor);
    return s.replace(anchor,()=>value);
}
const start=source.indexOf('        machine("studWelder"'),end=source.indexOf('        machine("millingMachine"',start);
assert(start>=0&&end>start);
let entry=source.slice(start,end);
for(const [oldText,next] of [[description,cap.description],[machineDescription,machine.description],[oldBaseRule,baseRule.message]]){
    for(const lang of ["en","de"]) entry=once(entry,quote(oldText[lang]),quote(next[lang]));
}
const oldRecipe='MeasureRecipe::CylinderAttach { radius: s("studRadius"), length: s("studLength") }';
const bind=k=>Array.isArray(recipe[k])?"["+recipe[k].map(p=>"s("+quote(p)+")").join(", ")+"]":"s("+quote(recipe[k])+")";
entry=once(entry,oldRecipe,"MeasureRecipe::StudWelderAxial { "+tool.map(k=>snake(k)+": "+bind(k)).join(", ")+" }");
const priorParams=entry.split("\n").find(x=>x.trimStart().startsWith('vec![length("studRadius"'));
const declarations=params.map(p=>"parameter("+quote(p.id)+", ("+quote(p.label.en)+", "+quote(p.label.de)+"), "+num(p.value)+
    ", ParameterUnit::"+p.unit[0].toUpperCase()+p.unit.slice(1)+", "+[p.min,p.max,p.step].map(num).join(", ")+")");
entry=once(entry,priorParams,"            vec!["+declarations.join(", ")+"],");
const rules=entry.split("\n").find(x=>x.includes('error("baseThickness"'));
const mainRule=rules.slice(0,rules.indexOf(')), warning("baseThicknessRecommended"')+2);
assert(mainRule.includes('error("baseThickness"')&&mainRule.endsWith("))"));
entry=once(entry,rules,mainRule.replace("stock(MinDimension)","stock(Height)")+"], edge_clearance(\"studRadius\", 2.0, 3.0)].concat(),");
const after=source.slice(0,start)+entry+source.slice(end);
const next=JSON.stringify(catalogue);
assert.equal(text.split(quote(before)).length,3);
const descriptor=text.replaceAll(quote(before),quote(next));
function pack(value){
    const data=Buffer.from(value),prefix=[];
    let length=data.length;
    while(length>=128){prefix.push(length%128+128);length=Math.floor(length/128);}
    return Buffer.concat([Buffer.from([...prefix,length]),data]);
}
const old=pack(before),index=packed.indexOf(old);
assert(index>=0&&packed.indexOf(old,index+old.length)<0);
const bytes=Buffer.concat([packed.subarray(0,index),pack(next),packed.subarray(index+old.length)]);
assert.equal(bytes.indexOf(pack(next)),index);
const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
assert.equal(fmt.exitCode,0,fmt.stderr.toString());
console.log("Stud Welder calibrated catalogue staged in Rust, JSON and packed formats.");
export const plannedEdits=[[paths[0],source,after],[paths[1],text,descriptor],[paths[2],packed,bytes]];
