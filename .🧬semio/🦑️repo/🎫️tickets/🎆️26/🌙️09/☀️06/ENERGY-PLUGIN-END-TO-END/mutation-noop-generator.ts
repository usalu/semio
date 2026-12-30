import {readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
import {parsePatch,applyPatch,createTwoFilesPatch} from "diff";
import {strict as assert} from "node:assert";
const ticket=import.meta.dirname, base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any", overlay=new Map<string,string>();
const [edits,...renames]=readFileSync(join(ticket,"mutation-fixture-parity.patch"),"utf8").split("diff --git ");
for(const h of parsePatch(edits!)){const path=h.newFileName!.replace(/^b\//,"");const result=applyPatch(readFileSync(path,"utf8"),h);assert.notEqual(result,false);overlay.set(path,result as string)}
for(const r of renames){const a=r.match(/^rename from (.+)$/m)?.[1],b=r.match(/^rename to (.+)$/m)?.[1];assert(a&&b);overlay.set(b,readFileSync(a,"utf8"))}
const read=(p:string)=>overlay.get(p)??readFileSync(p,"utf8");let patch="";
const operations=[{kind:"configure-air-system",dir:"🎛️air-system-design/🛠️configure",case:"✅️installs",id:"configure-air-system-keeps-design",previous:"configure-air-system-refuses-absent-loop"},{kind:"set-portable-weather",dir:"🔋️model/🌧️set-portable-weather",case:"✅️captures",id:"set-portable-weather-keeps-capture",previous:"set-portable-weather-refuses"},{kind:"replace-surface-with-apertures",dir:"🧱️surface/🪟️compound-vertices",case:"✅️moves",id:"replace-surface-with-apertures-keeps-rings",previous:"replace-surface-with-apertures-refuses-missing-host"}];
const docPath=join(base,"🔮️oracles/🔣️.json"),doc=JSON.parse(read(docPath)),catalog=doc.mutationCatalogs.find(x=>x.id==="energy-model-1-any");
for(const op of operations){const vector=catalog.vectors.find(x=>x.mutationId===op.kind);assert.equal(vector.scenarios.length,2);vector.scenarios.push({id:op.id,directoryName:"🟰️same"})}
patch+=createTwoFilesPatch("a/"+docPath,"b/"+docPath,read(docPath),JSON.stringify(doc,null,2)+"\n");
const feature=join(base,"🧪️tests/🏛️mutate-energy-model-1/🥒️.feature");let text=read(feature);
for(const op of operations){const anchor=`      | ${op.previous} | ${op.dir} | ${op.kind==="replace-surface-with-apertures"?"⛔️missing":"⛔️refuses"} |`;assert.equal(text.split(anchor).length-1,2);text=text.replaceAll(anchor,anchor+`\n      | ${op.id} | ${op.dir} | 🟰️same |`)}
patch+=createTwoFilesPatch("a/"+feature,"b/"+feature,read(feature),text);
const root=join(base,"🧪️tests/🧫️fixtures/🧬️mutations");
for(const op of operations){const origin=join(root,op.dir,op.case),dest=join(root,op.dir,"🟰️same"),snapshot=join(origin,"📸️snapshot/➡️after/🔣️.json"),state=JSON.parse(read(snapshot)),original=JSON.parse(read(join(origin,"🦠️mutation/🔣️.json")));let payload:any;
 if(op.kind==="configure-air-system")payload={mutation:"configureAirSystem",airLoopId:original.airLoopId,design:state.model.air_system_designs.find(x=>x.air_loop_id===original.airLoopId),index:null};
 else if(op.kind==="set-portable-weather")payload={mutation:"setPortableWeather",weatherLink:state.weatherLink,portableWeather:state.portableWeather};
 else payload={mutation:"replaceSurfaceWithApertures",id:original.id,newVerticesM:state.model.surfaces.find(x=>x.id===original.id).vertices_m,apertures:original.apertures.map(x=>({id:x.id,newVerticesM:state.model.fenestrations.find(y=>y.id===x.id).vertices_m}))};
 for(const leaf of ["📸️snapshot/⬅️before/🔣️.json","📸️snapshot/➡️after/🔣️.json"]){const target=join(dest,leaf);assert(resolve(target).length<=256);patch+=`diff --git a/${snapshot} b/${target}\nsimilarity index 100%\ncopy from ${snapshot}\ncopy to ${target}\n`}
 for(const [leaf,value] of [["🦠️mutation/🔣️.json",payload],["🔺️diff/🔣️.json",{}],["🎯️outcome/🔣️.json",{status:"no-op",messages:[{level:"warning",code:"mutation.no-op"}]}]] as const){const target=join(dest,leaf);patch+=createTwoFilesPatch("/dev/null","b/"+target,"",JSON.stringify(value,null,2)+"\n")}
}
writeFileSync(join(ticket,"mutation-noop-vectors.patch"),patch);
