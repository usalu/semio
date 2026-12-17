import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🧩️extensions/",edits=[];
const q=JSON.stringify,once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
const pack=s=>{const b=Buffer.from(s),h=[];let n=b.length;while(n>=128){h.push(n%128+128);n=Math.floor(n/128)}return Buffer.concat([Buffer.from([...h,n]),b])};
const fixture=JSON.parse(await readFile(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/SIMULATE-MACHINE-SPECIFIC-TOOLING-AND-OPERATIONS/chain-saw-square-cut.json","utf8"));
const names=["kerf","barLength","maxCutDepth","barWidth","noseRadius","upperClearance","lowerClearance"];
const housing=["housingX","housingY","housingZ"],handle=["handleX","handleY","handleZ"];
const parameter=(id,en,de,value,min,max,step)=>({id,label:{en,de},value,unit:"length",min,max,step});
for(const [dir,machineId,capId,family,caseId] of [["🪵️wood","chainSaw","roughCut","timber","timber-pass"],["🧱️concrete","diamondChainSaw","chainCut","diamondConcrete","concrete-pass"]]){
 const source=root+dir+"/🦀️.rs",mp=root+dir+"/🧩️component/🔣️.json",bp=root+dir+"/🧩️component/🛂️.descriptor.semio";
 const [before,text,packed]=await Promise.all([readFile(source,"utf8"),readFile(mp,"utf8"),readFile(bp)]);
 const desc=JSON.parse(text),payload=k=>desc[k].topicContributions.find(x=>x.payload?.machinesJson).payload,previous=payload("contributions").machinesJson;
 assert.equal(payload("manifest").machinesJson,previous);
 const catalogue=JSON.parse(previous),machine=catalogue.find(m=>m.id===machineId),cap=machine.capabilities.find(c=>c.id===capId),old=structuredClone(cap),tool=fixture.cases.find(c=>c.id===caseId).tool;
 assert.equal(cap.recipe.recipe,"bladeCut");
 const additions=[
  ...(family==="timber"?[parameter("maxCutDepth","Max Cut Depth","Maximale Schnitttiefe",0.45,0.25,0.9,0.05)]:[]),
  parameter("barWidth","Bar Width","Schwertbreite",tool.barWidth,0.02,0.1,0.001),
  parameter("noseRadius","Nose Radius","Spitzenradius",tool.noseRadius,0.01,0.05,0.0005),
  parameter("upperClearance","Upper Clearance","Oberer Freiraum",tool.upperClearance,0.005,0.1,0.001),
  parameter("lowerClearance","Lower Clearance","Unterer Freiraum",tool.lowerClearance,0.005,0.1,0.001),
  ...housing.map((id,i)=>parameter(id,["Housing X","Housing Y","Housing Z"][i],["Gehäuse X","Gehäuse Y","Gehäuse Z"][i],tool.housing[i],0.01,0.5,0.005)),
  ...handle.map((id,i)=>parameter(id,["Handle X","Handle Y","Handle Z"][i],["Griff X","Griff Y","Griff Z"][i],tool.handle[i],0.01,0.5,0.005)),
 ];
 cap.description=family==="timber"?{en:"Crosscuts a certified timber blank with a full-length guide bar and chain.",de:"Trennt einen geprüften Holzrohling mit vollständiger Schwert- und Kettenlänge."}:{en:"Crosscuts a certified concrete blank with a full-length diamond chain and guide bar.",de:"Trennt einen geprüften Betonrohling mit vollständiger Diamantkette und Schwertlänge."};
 cap.recipe={recipe:"chainBarCrosscut",family,...Object.fromEntries(names.map(k=>[k,k])),housing,handle};
 cap.parameters=[...old.parameters,...additions];
 if(family==="diamondConcrete")cap.rules=cap.rules.filter(r=>r.id!=="edgeDistanceRecommended");
 const start=before.indexOf('machine("'+machineId+'"'),begin=before.indexOf("vec![capability(",start),end=before.indexOf("))]),",begin);
 assert(start>=0&&begin>start&&end>begin);
 let block=before.slice(begin,end+5);
 block=once(block,"("+q(old.description.en)+", "+q(old.description.de)+")","("+q(cap.description.en)+", "+q(cap.description.de)+")");
 const original=family==="timber"?'MeasureRecipe::BladeCut { kerf: s("kerf"), length: s("barLength"), depth: s("barLength") }':'MeasureRecipe::BladeCut { kerf: s("kerf"), length: s("barLength"), depth: s("maxCutDepth") }';
 const snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
 const next="MeasureRecipe::ChainBarCrosscut { family: ChainBarFamily::"+(family==="timber"?"Timber":"DiamondConcrete")+", "+names.map(k=>snake(k)+': s('+q(k)+')').join(", ")+", housing: ["+housing.map(k=>'s('+q(k)+')').join(", ")+"], handle: ["+handle.map(k=>'s('+q(k)+')').join(", ")+"] }";
 block=once(block,original,next);
 const oldLast=old.parameters.at(-1),render=p=>'length('+q(p.id)+', ('+q(p.label.en)+', '+q(p.label.de)+'), '+[p.value,p.min,p.max,p.step].join(', ')+')';
 block=once(block,render(oldLast),render(oldLast)+", "+additions.map(render).join(", "));
 if(family==="diamondConcrete"){
  const remove=', warning("edgeDistanceRecommended", edge(), AtLeast, constant(0.05), 1.0, ("The plunge point is closer than 50 mm to the edge.", "Der Einstechpunkt liegt weniger als 50 mm vom Rand entfernt."))';
  block=once(block,remove,"");
 }
 let after=before.slice(0,begin)+block+before.slice(end+5);
 const imp=after.split("\n").find(l=>l.startsWith("use ")&&l.includes("MeasureRecipe"));
 if(!imp.includes("ChainBarFamily"))after=once(after,imp,imp.replace("MeasureRecipe","MeasureRecipe, ChainBarFamily"));
 for(const p of old.parameters)assert.deepEqual(cap.parameters.find(x=>x.id===p.id),p);
 assert.equal(cap.recipe.housing.length,3);assert.equal(cap.recipe.handle.length,3);
 const json=JSON.stringify(catalogue);assert.equal(text.split(q(previous)).length,3);
 const manifest=text.replaceAll(q(previous),q(json)),needle=pack(previous),at=packed.indexOf(needle);
 assert(at>=0&&packed.indexOf(needle,at+needle.length)<0);
 const binary=Buffer.concat([packed.subarray(0,at),pack(json),packed.subarray(at+needle.length)]),d=JSON.parse(manifest);
 assert.equal(d.manifest.topicContributions.find(x=>x.payload?.machinesJson).payload.machinesJson,json);
 assert.equal(d.contributions.topicContributions.find(x=>x.payload?.machinesJson).payload.machinesJson,json);
 assert(binary.includes(pack(json)));
 const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(fmt.exitCode,0,fmt.stderr.toString());
 edits.push([source,before,after],[mp,text,manifest],[bp,packed,binary]);
}
const inventory=JSON.parse(await readFile(root+"🧪️tests/🧫️fixtures/🔣️.json","utf8"));
for(const [catalog,id] of [["wood","chainSaw.roughCut"],["concrete","diamondChainSaw.chainCut"]])assert(inventory.find(x=>x.catalogId===catalog).capabilityIds.includes(id));
assert(!Bun.argv.includes("--apply"),"Dry-run only");
export const plannedEdits=edits;
console.log("Timber and concrete chain-bar catalogues staged across "+edits.length+" projections; no production writes.");
