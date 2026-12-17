import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { applyEdits, modify } from "jsonc-parser";
const base="✏️s/🔌️plugins/🏭️process/🧩️extensions/",dir=base+"🪵️wood/";
const paths=[dir+"🦀️.rs",dir+"🧩️component/🔣️.json",dir+"🧩️component/🛂️.descriptor.semio",base+"🧪️tests/🧫️fixtures/🔣️.json"];
const [before,text,packed,inventory]=await Promise.all(paths.map((p,i)=>readFile(p,i===2?undefined:"utf8")));
const desc=JSON.parse(text),payload=key=>desc[key].topicContributions.find(x=>x.payload?.machinesJson).payload;
const previous=payload("contributions").machinesJson;
assert.equal(payload("manifest").machinesJson,previous);
const catalog=JSON.parse(previous),machine=catalog.find(m=>m.id==="drillPress"),index=machine.capabilities.findIndex(c=>c.id==="bore");
assert(index>=0);
const old=machine.capabilities[index],forstner=JSON.stringify(machine.capabilities.find(c=>c.id==="forstner"));
assert.equal(old.recipe.recipe,"boreDrill");
const fields={radius:"bitRadius",pointAngle:"pointAngle",flutedDepth:"flutedDepth",stroke:"strokeDepth",boreDepth:"blindDepth",remainingWeb:"remainingWeb",clearance:"clearance"};
const deg=x=>x*Math.PI/180;
const entry=(id,en,de,value,min,max,step,unit="length")=>({id,label:{en,de},value,min,max,step,unit});
const added=[
 entry("pointAngle","Included Point Angle","Spitzenwinkel",deg(118),deg(100),deg(160),deg(1),"angle"),
 entry("flutedDepth","Usable Flute Depth","Nutzbare Spannutlänge",0.06,0.005,0.12,0.001),
 entry("blindDepth","Full-Diameter Depth","Bohrtiefe bei vollem Durchmesser",0.012,0.001,0.08,0.001),
 entry("remainingWeb","Remaining Web","Restwandstärke",0.002,0.0005,0.03,0.0005),
 entry("clearance","Breakthrough Clearance","Durchbruchfreiraum",0.0005,0.0001,0.004,0.0001),
];
const convert=through=>{
 const c=structuredClone(old);
 c.id=through?"bore":"blindBore";
 c.label=through?{en:"Through Pilot",de:"Durchgangsbohrung"}:{en:"Blind Bore",de:"Sackloch"};
 c.description=through?{en:"Feeds the timber twist bit until the full diameter clears the far face.",de:"Führt den Holzspiralbohrer bis zum vollständigen Durchbruch."}:{en:"Drills a full-diameter blind bore above a conical tip with remaining web.",de:"Bohrt ein Sackloch mit vollem Durchmesser über einer kegelförmigen Spitze und verbleibender Restwand."};
 c.recipe={recipe:"twistDrill",...fields,through,requiredMaterial:"timber"};
 c.parameters=c.parameters.map(p=>p.id==="strokeDepth"?{...p,label:{en:"Quill Stroke",de:"Pinolenhub"}}:p);
 c.parameters.splice(2,0,...added);
 c.rules=c.rules.filter(r=>through||r.id!=="stockHeight").map(r=>({...r,left:r.left.id==="strokeDepth"?{...r.left,id:through?"flutedDepth":"blindDepth"}:r.left}));
 return c;
};
const pilots=[convert(true),convert(false)];
machine.capabilities.splice(index,1,...pilots);
assert.equal(JSON.stringify(machine.capabilities.find(c=>c.id==="forstner")),forstner);
for(const c of pilots){
 for(const rule of ["swing","edgeDistance","edgeDistanceRecommended"]) assert(c.rules.some(r=>r.id===rule),rule);
 for(const id of Object.values(fields))assert(c.parameters.some(p=>p.id===id),id);
 assert.equal(c.recipe.requiredMaterial,"timber");
}
const replace=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
const q=JSON.stringify, snake=k=>k.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
const parameter=p=>(p.unit==="angle"?"parameter(":"length(")+q(p.id)+", ("+q(p.label.en)+", "+q(p.label.de)+"), "+p.value+", "+(p.unit==="angle"?"ParameterUnit::Angle, ":"")+[p.min,p.max,p.step].join(", ")+")";
const machineAt=before.indexOf('machine("drillPress"'),begin=before.indexOf('            capability("bore"',machineAt),end=before.indexOf('            capability("forstner"',begin);
assert(machineAt>=0&&begin>machineAt&&end>begin);
const block=before.slice(begin,end);
const authored=pilots.map((c,i)=>{
 let s=block,through=i===0;
 s=replace(s,'"bore", ("Bore", "Bohren")',q(c.id)+", ("+q(c.label.en)+", "+q(c.label.de)+")");
 s=replace(s,'("Twist or brad-point drilled hole.", "Bohrung mit Spiral- oder Zentrumbohrer.")',"("+q(c.description.en)+", "+q(c.description.de)+")");
 s=replace(s,'MeasureRecipe::BoreDrill { radius: s("bitRadius"), depth: s("strokeDepth") }',"MeasureRecipe::TwistDrill { "+Object.entries(fields).map(([field,id])=>snake(field)+": s("+q(id)+")").join(", ")+", through: "+through+", required_material: StockMaterial::Timber }");
 const oldStroke='length("strokeDepth", ("Stroke Depth", "Bohrhub"), 0.1, 0.01, 0.15, 0.005)';
 s=replace(s,oldStroke,parameter(c.parameters.find(p=>p.id==="strokeDepth"))+", "+added.map(parameter).join(", "));
 s=replace(s,'slenderness("strokeDepth",','slenderness("'+(through?"flutedDepth":"blindDepth")+'",');
 if(!through)s=replace(s,'error("stockHeight", stock(Height), AtMost, param("strokeDepth"), 1.0, TOO_TALL), ',"");
 return s;
}).join("");
let after=before.slice(0,begin)+authored+before.slice(end);
const imports=after.split("\n").find(l=>l.startsWith("use ")&&l.includes("MeasureRecipe"));
if(!imports.includes("StockMaterial"))after=replace(after,imports,imports.replace("MeasureRecipe","MeasureRecipe, StockMaterial"));
const published=JSON.stringify(catalog);
assert.equal(text.split(JSON.stringify(previous)).length,3);
const manifest=text.replaceAll(JSON.stringify(previous),JSON.stringify(published));
const pack=s=>{const b=Buffer.from(s),h=[];let n=b.length;while(n>=128){h.push(n%128+128);n=Math.floor(n/128)}return Buffer.concat([Buffer.from([...h,n]),b])};
const needle=pack(previous),at=packed.indexOf(needle);
assert(at>=0&&packed.indexOf(needle,at+needle.length)<0);
const binary=Buffer.concat([packed.subarray(0,at),pack(published),packed.subarray(at+needle.length)]);
const inv=JSON.parse(inventory),wood=inv.findIndex(row=>row.catalogId==="wood"),machineIndex=inv[wood].machineIds.indexOf("drillPress"),ids=inv[wood].capabilityIds,position=ids.indexOf("drillPress.bore");
assert(wood>=0&&machineIndex>=0&&position>=0);
let fixture=applyEdits(inventory,modify(inventory,[wood,"capabilityCounts",machineIndex],inv[wood].capabilityCounts[machineIndex]+1,{}));
fixture=applyEdits(fixture,modify(fixture,[wood,"capabilityIds",position+1],"drillPress.blindBore",{isArrayInsertion:true}));
const finalDesc=JSON.parse(manifest);
assert.equal(finalDesc.manifest.topicContributions.find(x=>x.payload?.machinesJson).payload.machinesJson,published);
assert.equal(finalDesc.contributions.topicContributions.find(x=>x.payload?.machinesJson).payload.machinesJson,published);
assert(binary.includes(pack(published)));
assert.equal(JSON.parse(fixture)[wood].capabilityIds[position+1],"drillPress.blindBore");
const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
assert.equal(fmt.exitCode,0,fmt.stderr.toString());
if(Bun.argv.includes("--apply")){ const {writeFile}=await import("node:fs/promises"); const prior=[before,text,packed,inventory], next=[after,manifest,binary,fixture]; for(let i=0;i<paths.length;i++)assert.deepEqual(await readFile(paths[i],i===2?undefined:"utf8"),prior[i],paths[i]); for(let i=0;i<paths.length;i++){assert.deepEqual(await readFile(paths[i],i===2?undefined:"utf8"),prior[i],paths[i]);await writeFile(paths[i],next[i]);} }
console.log((Bun.argv.includes("--apply") ? "Published" : "Verified prospective") + " timber Drill Press catalogue and immutable descriptor");
