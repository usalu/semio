import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const root=resolve(process.env.HOME!,"Library/Caches/semio/host-capacity");
const status=await import(resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts"));
const decision=await import(resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts"));
const policy=decision.readHostCapacityPolicyV1(JSON.parse(readFileSync(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"),"utf8")).hostCapacity);
const now=Date.now(),grants=status.readGrants(root,now,policy,undefined,undefined,false),waiters=status.readWaiters(root,now,policy,undefined,false),host=decision.withUnmanagedHostV1(JSON.parse(readFileSync(resolve(root,"sample.json"),"utf8")).host,grants);
for(const row of grants.filter((row:any)=>[79048,88193].includes(row.pid)))console.log(JSON.stringify({id:row.id,pid:row.pid,observed:row.observedMegabytes,proof:!!row.observedTree,scope:row.observedTree?.scope}));
console.log(JSON.stringify({host,evaluation:decision.evaluateHostCapacityV1(policy,host,grants,waiters,now),waiters}));
