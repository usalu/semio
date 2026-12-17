import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🧩️extensions/",dir=root+"🪵️wood/";
const paths=[dir+"🦀️.rs",dir+"🧩️component/🔣️.json",dir+"🧩️component/🛂️.descriptor.semio",root+"🧪️tests/🧫️fixtures/🔣️.json"];
const [before,text,packed,inventory]=await Promise.all(paths.map((p,i)=>readFile(p,i===2?undefined:"utf8")));
const desc=JSON.parse(text),payload=k=>desc[k].topicContributions.find(x=>x.payload?.machinesJson).payload;
const previous=payload("contributions").machinesJson;assert.equal(previous,payload("manifest").machinesJson);
const catalog=JSON.parse(previous),machine=catalog.find(m=>m.id==="circularSaw"),cap=machine.capabilities.find(c=>c.id==="plungeGroove");
assert.equal(cap.recipe.recipe,"slotCut");
const p=(id,en,de,value,min,max,step)=>({id,label:{en,de},value,unit:"length",min,max,step});
const oldTravel=cap.parameters.find(p=>p.id==="slotLength");
const parameters=[
 p("bladeRadius","Blade Radius","Sägeblattradius",0.0825,0.065,0.15,0.0005),
 p("kerf","Kerf","Schnittfuge",0.0022,0.001,0.004,0.0002),
 p("depth","Plunge Depth","Tauchtiefe",0.009,0.002,0.06,0.001),
 p("minWeb","Minimum Remaining Web","Minimaler Reststeg",0.01,0.001,0.05,0.001),
 p("travel","Maximum Feed","Maximaler Vorschub",0.22,oldTravel.min,oldTravel.max,oldTravel.step),
];
const description={en:"Plunges a 165 mm circular blade into the top face and follows a stopped groove with curved ends.",de:"Taucht ein 165-mm-Sägeblatt in die Oberseite und schneidet eine begrenzte Nut mit gerundeten Enden."};
cap.description=description;
cap.recipe={recipe:"plungeGroove",radius:"bladeRadius",kerf:"kerf",depth:"depth",minWeb:"minWeb",travel:"travel"};
cap.parameters=parameters;
cap.rules=cap.rules.filter(r=>!["edgeDistance","edgeDistanceRecommended"].includes(r.id)).map(r=>({...r,right:r.right.id==="slotDepth"?{...r.right,id:"depth"}:r.right}));
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)},q=JSON.stringify;
const start=before.indexOf('            capability("plungeGroove"'),end=before.indexOf("        ]),",start);assert(start>=0&&end>start);
let block=before.slice(start,end);
block=once(block,'("Plunges the blade into the face to cut a groove.", "Taucht das Blatt in die Fläche ein und schneidet eine Nut.")',"("+q(description.en)+", "+q(description.de)+")");
block=once(block,'MeasureRecipe::SlotCut { width: s("slotWidth"), length: s("slotLength"), depth: s("slotDepth") }','MeasureRecipe::PlungeGroove { radius: s("bladeRadius"), kerf: s("kerf"), depth: s("depth"), min_web: s("minWeb"), travel: s("travel") }');
const oldParams='vec![length("slotWidth", ("Groove Width", "Nutbreite"), 0.004, 0.002, 0.02, 0.001), length("slotLength", ("Groove Length", "Nutlänge"), 0.2, 0.05, 0.8, 0.01), length("slotDepth", ("Groove Depth", "Nuttiefe"), 0.02, 0.002, 0.06, 0.001)]';
const render=p=>'length('+q(p.id)+', ('+q(p.label.en)+', '+q(p.label.de)+'), '+[p.value,p.min,p.max,p.step].join(', ')+')';
block=once(block,oldParams,'vec!['+parameters.map(render).join(', ')+']');
block=block.replaceAll('param("slotDepth")','param("depth")');
block=once(block,'], edge_clearance("slotLength", 0.5, 0.75)].concat()',']] .concat()');
const source=before.slice(0,start)+block+before.slice(end),published=JSON.stringify(catalog);
assert.equal(text.split(JSON.stringify(previous)).length,3);
const manifest=text.replaceAll(JSON.stringify(previous),JSON.stringify(published));
const pack=s=>{const b=Buffer.from(s),h=[];let n=b.length;while(n>=128){h.push(n%128+128);n=Math.floor(n/128)}return Buffer.concat([Buffer.from([...h,n]),b])};
const needle=pack(previous),at=packed.indexOf(needle);assert(at>=0&&packed.indexOf(needle,at+needle.length)<0);
const binary=Buffer.concat([packed.subarray(0,at),pack(published),packed.subarray(at+needle.length)]);
const d=JSON.parse(manifest);assert.equal(d.manifest.topicContributions.find(x=>x.payload?.machinesJson).payload.machinesJson,published);assert.equal(d.contributions.topicContributions.find(x=>x.payload?.machinesJson).payload.machinesJson,published);assert(binary.includes(pack(published)));
const inv=JSON.parse(inventory),wood=inv.find(r=>r.catalogId==="wood");assert(wood.capabilityIds.includes("circularSaw.plungeGroove"));
const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--emit","stdout"],{stdin:Buffer.from(source),stdout:"ignore",stderr:"pipe"});assert.equal(fmt.exitCode,0,fmt.stderr.toString());
assert(!Bun.argv.includes("--apply"),"Dry-run only");
console.log("Circular-saw stopped plunge source and descriptors staged, inventory unchanged; no production writes.");

export const plannedEdits=[[paths[0],before,source],[paths[1],text,manifest],[paths[2],packed,binary]];
