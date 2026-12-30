import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {strict as assert} from "node:assert";
import {parsePatch,applyPatch} from "diff";
import Ajv from "ajv";
const ticket=import.meta.dirname, base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any", overlay=new Map<string,string>();
const read=(path:string)=>overlay.get(path)??readFileSync(path,"utf8");
function overlayPatch(name:string){const [first,...parts]=readFileSync(join(ticket,name),"utf8").split("diff --git ");function edits(text:string){for(const h of parsePatch(text)){if(!h.newFileName)continue;const dest=h.newFileName.replace(/^b\//,""),src=h.oldFileName==="/dev/null"?"":read(h.oldFileName!.replace(/^a\//,"")),result=applyPatch(src,h);assert.notEqual(result,false,dest);overlay.set(dest,result as string)}}edits(first!);for(const section of parts){const a=section.match(/^(?:rename|copy) from (.+)$/m)?.[1],b=section.match(/^(?:rename|copy) to (.+)$/m)?.[1];assert(a&&b);overlay.set(b,read(a));const extra=section.indexOf("===================================================================\n--- ");if(extra>=0)edits(section.slice(extra))}}
overlayPatch("mutation-fixture-parity.patch");overlayPatch("mutation-noop-vectors.patch");
const metadata=[...overlay.entries()].filter(([path])=>!path.includes("/🧪️tests/🧫️fixtures/🧬️mutations/"));
const {createTwoFilesPatch}=await import("diff");let consolidated="";
for(const [path,value] of metadata){const original=readFileSync(path,"utf8");if(original!==value)consolidated+=createTwoFilesPatch("a/"+path,"b/"+path,original,value)}
const sourcePatch=readFileSync(join(ticket,"mutation-fixture-parity.patch"),"utf8"),renames=sourcePatch.split("diff --git ").slice(1).map(s=>"diff --git "+s);
const copyPatch=readFileSync(join(ticket,"mutation-noop-vectors.patch"),"utf8"),copies=copyPatch.split("diff --git ").slice(1);
for(const section of copies){const end=section.indexOf("===================================================================\n--- ");const copy=end<0?section:section.slice(0,end);consolidated+="diff --git "+copy.replaceAll("🎛️air-system-design/🛠️configure/✅️installs/📸️snapshot/➡️after", "🌬️air-system-design/🛠️configure/✅️installs/📸️snapshot/➡️after");if(end>=0)consolidated+=section.slice(end)}
consolidated+=renames.join("");
await Bun.write(join(ticket,"mutation-fixture-complete.patch"),consolidated);
const schema={type:"object",required:["status","messages"],additionalProperties:false,properties:{status:{const:"no-op"},messages:{type:"array",minItems:1,maxItems:1,items:{type:"object",required:["level","code"],properties:{level:{const:"warning"},code:{const:"mutation.no-op"}}}}}};const validate=new Ajv({strict:false}).compile(schema);
const root=join(base,"🧪️tests/🧫️fixtures/🧬️mutations"),ops=["🎛️air-system-design/🛠️configure","🔋️model/🌧️set-portable-weather","🧱️surface/🪟️compound-vertices"];
for(const dir of ops){const path=join(root,dir,"🟰️same"),get=(part:string)=>JSON.parse(read(join(path,part,"🔣️.json"))),before=get("📸️snapshot/⬅️before"),after=get("📸️snapshot/➡️after"),payload=get("🦠️mutation"),outcome=get("🎯️outcome");assert(validate(outcome),JSON.stringify(validate.errors));assert.deepEqual(get("🔺️diff"),{});assert.deepEqual(before,after);
 if(payload.mutation==="configureAirSystem"){assert.equal(payload.index,null);assert(before.model.air_loops.some(x=>x.id===payload.airLoopId));assert.deepEqual(before.model.air_system_designs.find(x=>x.air_loop_id===payload.airLoopId),payload.design)}
 if(payload.mutation==="setPortableWeather"){assert.deepEqual(before.weatherLink,payload.weatherLink);assert.deepEqual(before.portableWeather,payload.portableWeather);assert(["checkpoint","snapshot"].includes(payload.portableWeather.link.pin.kind))}
 if(payload.mutation==="replaceSurfaceWithApertures"){assert.deepEqual(before.model.surfaces.find(x=>x.id===payload.id).vertices_m,payload.newVerticesM);for(const x of payload.apertures)assert.deepEqual(before.model.fenestrations.find(y=>y.id===x.id).vertices_m,x.newVerticesM)}
}
const oracle=JSON.parse(read(join(base,"🔮️oracles/🔣️.json"))),catalog=oracle.mutationCatalogs.find(x=>x.id==="energy-model-1-any"),feature=read(join(base,"🧪️tests/🏛️mutate-energy-model-1/🥒️.feature"));for(const kind of ["configure-air-system","set-portable-weather","replace-surface-with-apertures"]){const vector=catalog.vectors.find(x=>x.mutationId===kind);assert.equal(vector.scenarios.length,3);const last=vector.scenarios[2];assert.equal(last.directoryName,"🟰️same");assert.equal(feature.split(`| ${last.id} |`).length-1,2)}
console.log("Three no-op fixture overlays match exact prior state, warnings, empty diffs and registration");
