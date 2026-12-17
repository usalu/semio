import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🧩️extensions/",dir=root+"🪵️wood/";
const paths=[dir+"🦀️.rs",dir+"🧩️component/🔣️.json",dir+"🧩️component/🛂️.descriptor.semio",root+"🧪️tests/🧫️fixtures/🔣️.json"];
const [before,text,packed,inventory]=await Promise.all(paths.map((p,i)=>readFile(p,i===2?undefined:"utf8")));
const desc=JSON.parse(text),payload=k=>desc[k].topicContributions.find(x=>x.payload?.machinesJson).payload;
const previous=payload("contributions").machinesJson;assert.equal(previous,payload("manifest").machinesJson);
const catalog=JSON.parse(previous),machine=catalog.find(m=>m.id==="tableSaw"),cap=machine.capabilities.find(c=>c.id==="dado");
assert.equal(cap.recipe.recipe,"slotCut");
const p=(id,en,de,value,min,max,step)=>({id,label:{en,de},value,unit:"length",min,max,step});
const oldTravel=cap.parameters.find(p=>p.id==="slotLength");
const parameters=[
 p("stackRadius","Stack Radius","Nutsatzradius",0.1016,0.05,0.2,0.001),
 p("stackWidth","Stack Width","Nutsatzbreite",0.012,0.003,0.03,0.001),
 p("exposure","Blade Exposure","Blattüberstand",0.008,0.002,0.05,0.001),
 p("remainingWeb","Minimum Remaining Web","Minimaler Reststeg",0.01,0.001,0.05,0.001),
 p("travel","Feed Travel","Vorschubweg",oldTravel.value,oldTravel.min,oldTravel.max,oldTravel.step),
];
const description={en:"Feeds timber completely over an installed 203.2 mm dado stack to cut an underside groove.",de:"Führt Holz vollständig über einen installierten Nutsatz mit 203,2 mm Durchmesser für eine unterseitige Nut."};
const web={en:"The remaining web above the groove is too small.",de:"Der verbleibende Steg über der Nut ist zu gering."};
cap.description=description;
cap.recipe={recipe:"dadoCut",radius:"stackRadius",width:"stackWidth",exposure:"exposure",remainingWeb:"remainingWeb",travel:"travel"};
cap.parameters=parameters;
cap.rules=cap.rules.map(r=>({...r,left:r.left.id==="slotDepth"?{...r.left,id:"exposure"}:r.left,right:r.right.id==="slotDepth"?{...r.right,id:"exposure"}:r.right.id==="slotWidth"?{...r.right,id:"stackWidth"}:r.right,...(r.id.startsWith("remainingThickness")?{message:web}:{})}));
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)},q=JSON.stringify;
const start=before.indexOf('            capability("dado"'),end=before.indexOf("        ]),",start);assert(start>=0&&end>start);
let block=before.slice(start,end);
block=once(block,'("Cuts a wide groove with a stacked dado set.", "Schneidet eine breite Nut mit einem Nutsägesatz.")',"("+q(description.en)+", "+q(description.de)+")");
block=once(block,'MeasureRecipe::SlotCut { width: s("slotWidth"), length: s("slotLength"), depth: s("slotDepth") }','MeasureRecipe::DadoCut { radius: s("stackRadius"), width: s("stackWidth"), exposure: s("exposure"), remaining_web: s("remainingWeb"), travel: s("travel") }');
const oldParams='vec![length("slotWidth", ("Groove Width", "Nutbreite"), 0.012, 0.003, 0.03, 0.001), length("slotLength", ("Groove Length", "Nutlänge"), 0.3, 0.05, 1.0, 0.01), length("slotDepth", ("Groove Depth", "Nuttiefe"), 0.02, 0.002, 0.05, 0.001)]';
const render=p=>'length('+q(p.id)+', ('+q(p.label.en)+', '+q(p.label.de)+'), '+[p.value,p.min,p.max,p.step].join(', ')+')';
block=once(block,oldParams,'vec!['+parameters.map(render).join(', ')+']');
block=block.replaceAll('param("slotDepth")','param("exposure")').replaceAll('param("slotWidth")','param("stackWidth")');
block=once(block,'param("exposure"), 2.0, WEB','param("exposure"), 2.0, ('+q(web.en)+', '+q(web.de)+')');
block=once(block,'param("exposure"), 3.0, WEB','param("exposure"), 3.0, ('+q(web.en)+', '+q(web.de)+')');
const source=before.slice(0,start)+block+before.slice(end),published=JSON.stringify(catalog);
assert.equal(text.split(JSON.stringify(previous)).length,3);
const manifest=text.replaceAll(JSON.stringify(previous),JSON.stringify(published));
const pack=s=>{const b=Buffer.from(s),h=[];let n=b.length;while(n>=128){h.push(n%128+128);n=Math.floor(n/128)}return Buffer.concat([Buffer.from([...h,n]),b])};
const needle=pack(previous),at=packed.indexOf(needle);assert(at>=0&&packed.indexOf(needle,at+needle.length)<0);
const binary=Buffer.concat([packed.subarray(0,at),pack(published),packed.subarray(at+needle.length)]);
const d=JSON.parse(manifest);assert.equal(d.manifest.topicContributions.find(x=>x.payload?.machinesJson).payload.machinesJson,published);
assert.equal(d.contributions.topicContributions.find(x=>x.payload?.machinesJson).payload.machinesJson,published);
assert(binary.includes(pack(published)));
const inv=JSON.parse(inventory),wood=inv.find(r=>r.catalogId==="wood");assert(wood.capabilityIds.includes("tableSaw.dado"));
assert.equal(parameters.find(p=>p.id==="travel").value,oldTravel.value);
const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--emit","stdout"],{stdin:Buffer.from(source),stdout:"ignore",stderr:"pipe"});assert.equal(fmt.exitCode,0,fmt.stderr.toString());
if(Bun.argv.includes("--apply")){ const {writeFile}=await import("node:fs/promises");const a=[before,text,packed,inventory],b=[source,manifest,binary,inventory];for(let i=0;i<3;i++){assert.deepEqual(await readFile(paths[i],i===2?undefined:"utf8"),a[i],paths[i]);await writeFile(paths[i],b[i]);} }
console.log("Table saw dado staged in source, duplicated JSON and packed descriptor; unchanged inventory verified; no production writes.");
