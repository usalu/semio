import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🧩️extensions/",dir=root+"🔩️metal/";
const paths=[dir+"🦀️.rs",dir+"🧩️component/🔣️.json",dir+"🧩️component/🛂️.descriptor.semio",root+"🧪️tests/🧫️fixtures/🔣️.json"];
const [before,text,packed,inventory]=await Promise.all(paths.map((p,i)=>readFile(p,i===2?undefined:"utf8")));
const desc=JSON.parse(text),payload=k=>desc[k].topicContributions.find(x=>x.payload?.machinesJson).payload,previous=payload("contributions").machinesJson;assert.equal(previous,payload("manifest").machinesJson);
const catalogue=JSON.parse(previous),machine=catalogue.find(m=>m.id==="coldSaw"),cap=machine.capabilities.find(c=>c.id==="coldCut"),old=structuredClone(cap);
assert.equal(cap.recipe.recipe,"discCut");
const p=(id,en,de,value,min,max,step,unit="length")=>({id,label:{en,de},value,unit,min,max,step});
const fields=[
 p("bladeRadius","Blade Radius","Sägeblattradius",.1425,.1,.25,.0025),
 old.parameters.find(p=>p.id==="kerf"),
 p("armLength","Arm Length","Armlänge",.25,.1,.8,.01),
 p("spindleRadius","Spindle Radius","Spindelradius",.025,.005,.1,.001),
 p("spindleWidth","Spindle Width","Spindelbreite",.03,.005,.2,.001),
 p("guardWidth","Guard Width","Schutzbreite",.03,.005,.2,.001),
 p("guardHeight","Guard Height","Schutzhöhe",.04,.005,.2,.001),
 p("armWidth","Arm Width","Armbreite",.03,.005,.2,.001),
 p("maxWidth","Maximum Width","Maximale Breite",.095,.03,.2,.005),
 {...old.parameters.find(p=>p.id==="maxCutDepth"),id:"maxHeight",label:{en:"Maximum Height",de:"Maximale Höhe"}},
 p("minClampLength","Minimum Clamp Length","Minimale Spannlänge",.04,.005,.2,.005),
 p("minOffcutLength","Minimum Offcut Length","Minimale Abschnittlänge",.04,.005,.2,.005),
 p("viseClearance","Vise Clearance","Schraubstockfreiraum",.01,.001,.1,.001),
 p("jawThickness","Jaw Thickness","Backendicke",.015,.005,.1,.001),
 p("jawLength","Jaw Length","Backenlänge",.12,.04,.5,.005),
 p("slotWidth","Table Slot Width","Tischnutbreite",.012,.003,.1,.001),
 p("slotClearance","Table Slot Clearance","Tischnutfreiraum",.001,.0005,.02,.0005),
 p("pivotHeight","Pivot Height","Drehpunkthöhe",.38,.1,1,.01),
 p("pivotOffsetX","Pivot Offset X","Drehpunktversatz X",0,-.5,.5,.01),
 p("startAngle","Start Angle","Startwinkel",-1,-1.5707963267948966,0,.01,"angle"),
 p("endAngle","End Angle","Endwinkel",0,-1.5707963267948966,0,.01,"angle"),
 p("pivotSizeX","Pivot Size X","Drehpunktgröße X",.06,.01,.3,.005),
 p("pivotSizeY","Pivot Size Y","Drehpunktgröße Y",.06,.01,.3,.005),
 p("pivotSizeZ","Pivot Size Z","Drehpunktgröße Z",.06,.01,.3,.005),
 p("slotStartX","Table Slot Start X","Tischnutanfang X",-.39,-1,0,.01),
 p("slotEndX","Table Slot End X","Tischnutende X",.16,0,1,.01),
];
const scalar=["bladeRadius","kerf","armLength","spindleRadius","spindleWidth","guardWidth","guardHeight","armWidth","maxWidth","maxHeight","minClampLength","minOffcutLength","viseClearance","jawThickness","jawLength","slotWidth","slotClearance","pivotHeight","pivotOffsetX","startAngle","endAngle"];
const pivot=["pivotSizeX","pivotSizeY","pivotSizeZ"],slot=["slotStartX","slotEndX"];
cap.description={en:"Makes a square crosscut with a pivoting cold saw and a supported vise.",de:"Führt einen rechtwinkligen Trennschnitt mit schwenkbarer Kaltkreissäge und Schraubstock aus."};
cap.recipe={recipe:"coldSawCrosscut",...Object.fromEntries(scalar.map(k=>[k,k])),pivotSize:pivot,slotX:slot};cap.parameters=fields;
cap.rules=old.rules.map(r=>({...r,left:r.left.id==="maxCutDepth"?{...r.left,id:"maxHeight"}:r.left,right:r.right.id==="maxCutDepth"?{...r.right,id:"maxHeight"}:r.right.id==="bladeDiameter"?{...r.right,id:"bladeRadius"}:r.right,...(r.id==="bladeReach"?{factor:.8}:{})}));
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)},q=JSON.stringify,snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
const start=before.indexOf('machine("coldSaw"'),begin=before.indexOf("vec![capability(",start),end=before.indexOf("))]),",begin);assert(start>=0&&begin>start&&end>begin);
let block=before.slice(begin,end+5);
block=once(block,"("+q(old.description.en)+", "+q(old.description.de)+")","("+q(cap.description.en)+", "+q(cap.description.de)+")");
const oldRecipe='MeasureRecipe::DiscCut { diameter: s("bladeDiameter"), kerf: s("kerf"), orientation: semio_s_artifact_process_process3d_model::snapshot::DiscOrientation::Miter { angle: s("miterAngle") } }';
const recipe="MeasureRecipe::ColdSawCrosscut { "+scalar.map(k=>snake(k)+': s('+q(k)+')').join(", ")+", pivot_size: ["+pivot.map(k=>'s('+q(k)+')').join(", ")+"], slot_x: ["+slot.map(k=>'s('+q(k)+')').join(", ")+"] }";
block=once(block,oldRecipe,recipe);
const pstart=block.indexOf("            vec![length("),pend=block.indexOf("\n            vec![error(",pstart);assert(pstart>=0&&pend>pstart);
const render=p=>(p.unit==="angle"?"parameter(":"length(")+q(p.id)+", ("+q(p.label.en)+", "+q(p.label.de)+"), "+p.value+", "+(p.unit==="angle"?"ParameterUnit::Angle, ":"")+[p.min,p.max,p.step].join(", ")+")";
block=block.slice(0,pstart)+"            vec!["+fields.map(render).join(", ")+"],"+block.slice(pend);
block=block.replaceAll('param("maxCutDepth")','param("maxHeight")');block=once(block,'param("bladeDiameter"), 0.4','param("bladeRadius"), 0.8');
const after=before.slice(0,begin)+block+before.slice(end+5),json=JSON.stringify(catalogue);assert.equal(text.split(q(previous)).length,3);
const manifest=text.replaceAll(q(previous),q(json)),pack=s=>{const b=Buffer.from(s),h=[];let n=b.length;while(n>=128){h.push(n%128+128);n=Math.floor(n/128)}return Buffer.concat([Buffer.from([...h,n]),b])},needle=pack(previous),at=packed.indexOf(needle);assert(at>=0&&packed.indexOf(needle,at+needle.length)<0);
const binary=Buffer.concat([packed.subarray(0,at),pack(json),packed.subarray(at+needle.length)]),d=JSON.parse(manifest);
assert.equal(d.manifest.topicContributions.find(x=>x.payload?.machinesJson).payload.machinesJson,json);assert.equal(d.contributions.topicContributions.find(x=>x.payload?.machinesJson).payload.machinesJson,json);assert(binary.includes(pack(json)));
const inv=JSON.parse(inventory);assert(inv.find(r=>r.catalogId==="metal").capabilityIds.includes("coldSaw.coldCut"));
const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(fmt.exitCode,0,fmt.stderr.toString());
export const plannedEdits=[[paths[0],before,after],[paths[1],text,manifest],[paths[2],packed,binary]];
console.log("Cold saw installed zero-miter catalogue and descriptor staged; no production writes.");
