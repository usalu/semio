import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import {Validator} from "jsonschema";
const dir=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/",read=p=>JSON.parse(readFileSync(dir+p,"utf8"));
const f=read("🧪️puzzle5d-presentation-retained.json"),schema=read("🔣️puzzle5d-presentation-retained.json");assert(new Validator().validate(f,schema).valid);
// Reference only: the native host/cursor implementations are not exercised.
function run(c){
 let retained=false,closed=false,pages=0,bytes=[];
 const finish=(status,value)=>{retained=false;closed=true;return {status,value,pages,closed,retained};};
 if(c.generation!==f.source.generation||c.revision!==f.source.revision)return finish("stale");
 const row=f.source.rows[c.index];if(!row)return finish("missing");
 const raw=Buffer.from(JSON.stringify(row),"utf8");if(c.capacityGrant<raw.length||c.copyGrant===0)return {status:"yield",pages,closed:false,retained:false};
 retained=true;while(bytes.length<raw.length){const count=Math.min(c.copyGrant,f.invariants.maxPerTurnBytes,raw.length-bytes.length);assert(count>0);bytes.push(...raw.subarray(bytes.length,bytes.length+count));pages++;if(c.cancelAfterPages===pages)return finish("cancelled");}
 const decoded=JSON.parse(Buffer.from(bytes).toString("utf8"));return finish("complete",decoded);
}
for(const c of f.cases){const x=run(c);assert.equal(x.status,c.expected,c.id);assert.equal(x.status==="complete",c.publish,c.id);if(x.status!=="yield")assert(x.closed&&!x.retained,c.id);if(x.status==="complete")assert.deepEqual(x.value,f.source.rows[c.index]);}
assert(f.invariants.snapshotHeldUntilRetired&&!f.invariants.unfundedAllocation&&f.invariants.closeReleasesPartialOwner);console.log("retained presentation quote/revision/close reference vectors passed; no native work executed");
