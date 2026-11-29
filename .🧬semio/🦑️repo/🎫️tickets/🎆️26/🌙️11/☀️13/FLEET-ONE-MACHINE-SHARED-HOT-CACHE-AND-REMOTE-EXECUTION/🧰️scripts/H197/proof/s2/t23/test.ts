/** 🛡️ Contract of the shared retention rule: guarded below the minimum age, least recently read first otherwise, equal to an independent Python model, and the eviction summary counts the removals that broke the rule.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{HOST_BUDGET_RETENTION_POLICY_V1 as policy,hostBudgetEvictionLinesV1,hostBudgetEvictionSummaryV1,hostBudgetRetentionOrderV1,type EvictionRowV1,type HostBudgetRetentionCandidateV1}from"../m21.ts";
import schema from"../m24.json"with{type:"json"};
import{planRemoteCacheCollectionV1}from"../m110.ts";
import buildPolicy from"../m137.json"with{type:"json"};

const run=spawnSync("python3",["-I",fileURLToPath(new URL("file:///Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H197/proof/s2/m22.py")),"gen","300","180"],{encoding:"utf8",maxBuffer:2**26});
const cases=JSON.parse(run.stdout) as{nowMs:number;minimumAgeMs:number;candidates:HostBudgetRetentionCandidateV1[];expected:unknown}[];
test("the order equals the Python model on 300 seeded cases and validates its schema",()=>{
 expect(run.status,run.stderr).toBe(0);
 cases.forEach((row,index)=>{expect(validateJsonSchemaSubset(schema.definitions.Case,row,schema),`case ${index}`).toEqual([]);expect(hostBudgetRetentionOrderV1(row.candidates,row.nowMs,row.minimumAgeMs),`case ${index}`).toEqual(row.expected);});
 expect(policy.minimumAgeMilliseconds).toBe(86400000);
});
const row=(reason:string,ageMs:number|null,bytes:number|null):EvictionRowV1=>({version:1,atMs:1000+(ageMs??0),pid:1,kind:"entry",reason,role:"test",ageMs,lastUseMs:null,bytes});
test("the summary counts rows, bytes, removals younger than the minimum age and reasons, in both languages",()=>{
 const summary=hostBudgetEvictionSummaryV1([row("lost-object",3600000,10),row("variant-cap",2*86400000,5),row("lost-object",null,null)]);
 expect(summary).toMatchObject({rows:3,bytes:15,young:1,byReason:{"lost-object":2,"variant-cap":1}});
 const lines=hostBudgetEvictionLinesV1(summary);expect(lines[0]).toContain("3 entries removed (1 younger than 24 h)");expect(lines[1]).toContain("Einträge entfernt");
 expect(hostBudgetEvictionLinesV1(hostBudgetEvictionSummaryV1([]))[0]).toContain("none recorded");
});

test("the remote cache collector guards and orders exactly as the shared rule does, and its policy declares no second minimum age",()=>{
 const now=10**11,day=policy.minimumAgeMilliseconds,rows=Array.from({length:40},(_,index)=>({key:"ns/k/"+String(index*7%40).padStart(2,"0")+"/"+index,size:1000,accessed:now-((index*13)%17)*3600000,created:now-((index*5)%6)*day/2}));
 const candidates=rows.map(row=>({id:row.key,bytes:row.size,createdMs:row.created,lastReadMs:row.accessed})),shared=hostBudgetRetentionOrderV1(candidates,now);
 const metas=new Map(rows.map(row=>[row.key,{storedAt:row.created}])),plan=planRemoteCacheCollectionV1(rows.map(row=>({key:row.key,size:row.size,accessed:row.accessed})),{maximumBytes:1,maximumAgeMilliseconds:0,now,minimumAgeMilliseconds:policy.minimumAgeMilliseconds},new Set(),{metas,graceMilliseconds:0} as never);
 expect(plan.map(row=>row.key)).toEqual(shared.eligible);expect(shared.guarded.length).toBeGreaterThan(0);expect(shared.eligible.length).toBeGreaterThan(0);
 expect(Object.keys((buildPolicy as unknown as{remoteCache:{server:{retention:Record<string,unknown>}}}).remoteCache.server.retention)).not.toContain("minimumAgeSeconds");
});
