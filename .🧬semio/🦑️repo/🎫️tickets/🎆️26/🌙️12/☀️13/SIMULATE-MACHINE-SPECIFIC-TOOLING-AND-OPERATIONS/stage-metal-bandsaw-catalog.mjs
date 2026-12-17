import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const dir="✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/", paths=[dir+"🦀️.rs",dir+"🧩️component/🔣️.json",dir+"🧩️component/🛂️.descriptor.semio"];
const [source,text,packed]=await Promise.all(paths.map((path,i)=>readFile(path,i===2?undefined:"utf8")));
const fixture=JSON.parse(await readFile(new URL("./metal-bandsaw-crosscut.json",import.meta.url),"utf8"));
const descriptor=JSON.parse(text),payload=side=>descriptor[side].topicContributions.find(row=>row.payload?.machinesJson).payload,previous=payload("manifest").machinesJson;
assert.equal(previous,payload("contributions").machinesJson);
const catalog=JSON.parse(previous),machine=catalog.find(row=>row.id==="metalBandSaw"),cap=machine.capabilities.find(row=>row.id==="bandCut");assert.equal(cap.recipe.recipe,"bladeCut");
const parameters=[
 ["kerf","Kerf","Schnittfuge",0.0008,0.003,0.0001],
 ["bladeWidth","Blade Width","Sägebandhöhe",0.006,0.05,0.001],
 ["throatDepth","Throat Depth","Ausladung",0.05,0.6,0.01],
 ["maxCutHeight","Max Cut Height","Maximale Schnitthöhe",0.025,0.4,0.005],
 ["minimumClampLength","Minimum Clamp Length","Minimale Spannlänge",0.01,0.2,0.005],
 ["minimumOffcutLength","Minimum Offcut Length","Minimale Restlänge",0.005,0.2,0.005],
 ["approachClearance","Approach Clearance","Anfahrabstand",0.001,0.05,0.001],
].map(([id,en,de,min,max,step])=>({id,label:{en,de},value:fixture.machine[id],unit:"length",min,max,step}));
for(const row of parameters)assert(row.value>=row.min&&row.value<=row.max,row.id);
const fields=parameters.map(row=>row.id),recipe={recipe:"horizontalBandCrosscut",...Object.fromEntries(fields.map(id=>[id,id]))};
const description={en:"A vertical straight-band crosscut of a clamped, aligned metal bar.",de:"Senkrechter Geradschnitt eines eingespannten, ausgerichteten Metallstabs mit dem Sägeband."};
cap.recipe=recipe;cap.parameters=parameters;cap.description=description;
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)},q=JSON.stringify;
const start=source.indexOf('        machine("metalBandSaw"'),end=source.indexOf('        machine("coldSaw"',start);assert(start>=0&&end>start);
let block=source.slice(start,end);
block=once(block,'("Straight cut with a bimetal band blade, coolant-lubricated.", "Gerader Schnitt mit Bimetall-Sägeband unter Kühlschmierung.")','('+q(description.en)+', '+q(description.de)+')');
block=once(block,'MeasureRecipe::BladeCut { kerf: s("kerf"), length: s("throatDepth"), depth: s("maxCutHeight") }','MeasureRecipe::HorizontalBandCrosscut { '+fields.map(id=>id.replace(/[A-Z]/g,c=>"_"+c.toLowerCase())+': s('+q(id)+')').join(', ')+' }');
const old='vec![length("kerf", ("Kerf", "Schnittfuge"), 0.0013, 0.0008, 0.003, 0.0001), length("throatDepth", ("Throat Depth", "Ausladung"), 0.35, 0.1, 0.6, 0.01), length("maxCutHeight", ("Max Cut Height", "Maximale Schnitthöhe"), 0.25, 0.05, 0.4, 0.005)]';
const render=row=>'length('+q(row.id)+', ('+q(row.label.en)+', '+q(row.label.de)+'), '+[row.value,row.min,row.max,row.step].join(', ')+')';block=once(block,old,'vec!['+parameters.map(render).join(', ')+']');
const after=source.slice(0,start)+block+source.slice(end),published=JSON.stringify(catalog);assert.equal(text.split(JSON.stringify(previous)).length,3);const updated=text.replaceAll(JSON.stringify(previous),JSON.stringify(published));
const pack=value=>{let b=Buffer.from(value),n=b.length,h=[];while(n>=128){h.push(n%128+128);n=Math.floor(n/128)}return Buffer.concat([Buffer.from([...h,n]),b])};
const needle=pack(previous),at=packed.indexOf(needle);assert(at>=0&&packed.indexOf(needle,at+needle.length)<0);const binary=Buffer.concat([packed.subarray(0,at),pack(published),packed.subarray(at+needle.length)]);
const decoded=JSON.parse(updated);for(const side of ["manifest","contributions"])assert.equal(decoded[side].topicContributions.find(row=>row.payload?.machinesJson).payload.machinesJson,published);assert(binary.includes(pack(published)));
assert(!Bun.argv.includes("--apply"),"Dry-run only");console.log("Horizontal metal bandsaw source and both JSON/packed descriptors staged and verified; no production writes.");
export const plannedEdits=[[paths[0],source,after],[paths[1],text,updated],[paths[2],packed,binary]];
