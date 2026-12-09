import {readFileSync} from 'node:fs';
const root='/Users/ueli/Documents/semio',library=root+'/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library';
const {runtimeCargoProvenanceV1,runtimeCargoConsumedInputsV1}=await import(library+'/🔍️discovery/🕸️runtime/🔎️verification/🟦️.ts');
const [observation]=runtimeCargoProvenanceV1(readFileSync(root+'/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/pe8-compiler-reserialized.json','utf8'));
const failed=[];for(const unit of observation.units.filter(u=>!u.message.profile.test&&u.inputs.every(input=>input.path.startsWith(root+'/.cache/b/r/m/cargo/home/registry/src/')))){const findings=runtimeCargoConsumedInputsV1(unit,path=>{try{return readFileSync(path)}catch{return undefined}},root);if(findings.length)failed.push({unit:unit.message.target.name,findings});}
console.log(JSON.stringify({units:observation.units.length,failed:failed.length,examples:failed.slice(0,10)}));
