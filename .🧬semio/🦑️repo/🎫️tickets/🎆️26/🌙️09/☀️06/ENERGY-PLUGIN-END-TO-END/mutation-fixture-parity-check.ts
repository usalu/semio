import {readFileSync,existsSync} from "node:fs";
import {join,resolve} from "node:path";
import {strict as assert} from "node:assert";
import {parsePatch,applyPatch} from "diff";
import Ajv from "ajv";
const root=resolve("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any"), base=resolve("."),overlay=new Map<string,string>();
const patch=readFileSync(new URL("./mutation-fixture-parity.patch",import.meta.url),"utf8"),[edits, ...renames]=patch.split("diff --git ");
for(const h of parsePatch(edits!)){const old=resolve(base,h.oldFileName!.replace(/^a\//,"")),dest=resolve(base,h.newFileName!.replace(/^b\//,""));const result=applyPatch(readFileSync(old,"utf8"),h);assert.notEqual(result,false,dest);overlay.set(dest,result as string)}
for(const rename of renames){const from=rename.match(/^rename from (.+)$/m)?.[1],to=rename.match(/^rename to (.+)$/m)?.[1];assert(from&&to);overlay.set(resolve(base,to),readFileSync(resolve(base,from),"utf8"))}
const read=(file:string)=>overlay.get(file)??readFileSync(file,"utf8"),mut=join(root,"🧬️schema/🧬️mutations"), feature=join(root,"🧪️tests/🏛️mutate-energy-model-1"), strings=(s:string)=>[...s.matchAll(/^    "([a-z0-9-]+)",$/gm)].map(x=>x[1]);
const roster=strings(read(join(mut,"🧪️tests/🔬️fixtures/🏷️kinds/🦀️.rs"))), directories=[...read(join(mut,"🧪️tests/🔬️fixtures/🗂️directories/🦀️.rs")).matchAll(/^    \("([^"\n]+)", "([^"\n]+)"\),$/gm)].map(x=>[x[1]!,x[2]!] as const);
const variants=[...read(join(mut,"🦀️.rs")).split("pub enum EnergyModelMutation {")[1]!.split("\n}")[0]!.matchAll(/^    ([A-Z][A-Za-z0-9]+)\(/gm)].map(x=>x[1]);
const desc=directories.map(([kind,dir])=>{const data=JSON.parse(read(join(mut,dir,"🔣️.json")));assert.equal(data.semanticKind,kind);return data.aggregateVariant});assert.deepEqual(desc,variants);assert.deepEqual(directories.map(x=>x[0]),roster);
const doc=JSON.parse(read(join(root,"🔮️oracles/🔣️.json"))),catalog=doc.mutationCatalogs.find(x=>x.id==="energy-model-1-any"),manifest=doc.mutationManifests.find(x=>x.artifact==="s.energy.model");assert.deepEqual(catalog.kinds,roster);const fk=strings(read(join(feature,"🏷️kinds/🦀️.rs")));assert.deepEqual(fk,roster);
const refs=JSON.parse(read(join(mut,"🔣️.json"))).oneOf.map(x=>x.$ref),text=read(join(feature,"🥒️.feature"));const ajv=new Ajv({strict:false});let cases=0;
for(const name of ["configure-air-system","set-portable-weather","replace-surface-with-apertures"]){const dir=directories.find(x=>x[0]===name)![1],vector=catalog.vectors.find(x=>x.mutationId===name),registration=manifest.mutations.find(x=>x.id===name),schema=JSON.parse(read(join(mut,dir,registration.payloadSchema)));assert(refs.includes(schema.$id));assert.equal(registration.productionDispatch.variant,desc[roster.indexOf(name)]);assert.equal(vector.scenarios.length,2);for(const scene of vector.scenarios){const line=`| ${scene.id} | ${dir} | ${scene.directoryName} |`;assert.equal(text.split(line).length-1,2);const folder=join(root,"🧪️tests/🧫️fixtures/🧬️mutations",dir,scene.directoryName);for(const part of ["📸️snapshot/⬅️before","🦠️mutation","📸️snapshot/➡️after","🔺️diff","🎯️outcome"]){const value=JSON.parse(read(join(folder,part,"🔣️.json")));assert(ajv.validate({type:"object"},value));}cases++}}
const fixture=(dir:string,scene:string,part:string)=>JSON.parse(read(join(root,"🧪️tests/🧫️fixtures/🧬️mutations",dir,scene,part,"🔣️.json")));
for(const [dir,good,bad] of [["🎛️air-system-design/🛠️configure","✅️installs","⛔️refuses"],["🔋️model/🌧️set-portable-weather","✅️captures","⛔️refuses"],["🧱️surface/🪟️compound-vertices","✅️moves","⛔️missing"]]){
 const previous=fixture(dir,bad,"📸️snapshot/⬅️before"),after=fixture(dir,bad,"📸️snapshot/➡️after");assert.deepEqual(after,previous);assert.equal(fixture(dir,bad,"🎯️outcome").status,"rejected");assert.equal(fixture(dir,good,"🎯️outcome").status,"applied");
 const payload=fixture(dir,good,"🦠️mutation"),next=fixture(dir,good,"📸️snapshot/➡️after"),diff=fixture(dir,good,"🔺️diff");
 if(payload.mutation==="configureAirSystem"){assert.deepEqual(next.model.air_system_designs,[payload.design]);assert.deepEqual(diff.model.air_system_designs,[payload.design]);}
 if(payload.mutation==="setPortableWeather"){assert.deepEqual(next.weatherLink,payload.weatherLink);assert.deepEqual(next.portableWeather,payload.portableWeather);assert.deepEqual(diff.weatherLink.link,payload.weatherLink);assert.deepEqual(diff.portableWeather.capture,payload.portableWeather);}
 if(payload.mutation==="replaceSurfaceWithApertures"){assert.deepEqual(next.model.surfaces.find(x=>x.id===payload.id).vertices_m,payload.newVerticesM);for(const row of payload.apertures)assert.deepEqual(next.model.fenestrations.find(x=>x.id===row.id).vertices_m,row.newVerticesM);}
}
console.log(`Virtual parity: ${roster.length} ordered mutations, ${cases} scenarios, 30 fixture documents parsed by Ajv`);
