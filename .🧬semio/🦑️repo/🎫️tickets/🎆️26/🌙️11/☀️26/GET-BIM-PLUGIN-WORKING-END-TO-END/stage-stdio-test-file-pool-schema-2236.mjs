import {readFileSync as r,writeFileSync as w,mkdirSync as mk} from "node:fs";
const t=import.meta.dir,stage=t+"/🗑️generated/stdio-test-file-pool-schema-2236";
const p="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧬️schema/🔣️.json";
const sha=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex"),b=r(p,"utf8"),pre=sha(b),old=JSON.parse(b),policy=old.definitions.Policy;
if(policy.required.includes("pool")||Object.hasOwn(policy.properties,"pool"))throw Error("test-file schema policy changed");
policy.required.splice(policy.required.indexOf("capacityWaitMs")+1,0,"pool");
const pool={description:"Per-file test pool width, cancellation grace, watchdog interval, and runtime variable names.",type:"object",additionalProperties:false,required:["concurrency","maximumConcurrency","graceMs","tickMs","variables"],properties:{
 concurrency:{type:"integer",minimum:1},maximumConcurrency:{type:"integer",minimum:1},graceMs:{type:"integer",minimum:0},tickMs:{type:"integer",minimum:1},
 variables:{type:"object",additionalProperties:false,required:["jobs","progress"],properties:{jobs:{type:"string",pattern:"^[A-Z][A-Z0-9_]*$"},progress:{type:"string",pattern:"^[A-Z][A-Z0-9_]*$"}}}
}};
const requirement='"capacityWaitMs",',count=(b.match(/"capacityWaitMs",/g)??[]).length;
if(count!==1)throw Error("required pool order preimage");
const field=/^([ \t]*)"capacityWaitMs": \{[\s\S]*?^\1\},/m;
const m=field.exec(b);if(!m)throw Error("capacity field schema shape");
const indent=m[1],j=JSON.stringify(pool,null,2).split("\n").join("\n"+indent);
const patched=b.replace(requirement,requirement+'\n'+indent+'  "pool",').replace(field,x=>x+'\n'+indent+'"pool": '+j+',');
const parsed=JSON.parse(patched);if(JSON.stringify(parsed.definitions.Policy.properties.pool)!==JSON.stringify(pool)||!parsed.definitions.Policy.required.includes("pool"))throw Error("pool schema placement");
if(sha(r(p))!==pre)throw Error("live schema moved");mk(stage);mk(stage+"/objects");const after=sha(patched);w(stage+"/objects/"+after,patched,{flag:"wx"});const manifest=JSON.stringify([[p,pre,after]])+"\n";w(stage+"/manifest.json",manifest,{flag:"wx"});console.log(JSON.stringify({manifest:sha(manifest),pre,after}));
