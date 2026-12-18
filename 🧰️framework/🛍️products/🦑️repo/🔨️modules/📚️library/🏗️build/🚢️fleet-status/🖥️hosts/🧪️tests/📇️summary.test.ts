/** 📇️ Contract: the summary of `repo fleet status` ends with the totals of the machines, the same in TypeScript, Rust and an independent Python oracle.
 * @see ../📇️summary/🟦️.ts
 * @see ./🧫️summary.json */
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {HOSTS_POLICY_V1} from "../🟦️.ts";
import {hostsSummaryLineV1,hostsSummaryV1,readHostsSummaryLineV1,type HostsSummaryRecordV1} from "../📇️summary/🟦️.ts";
import cases from "./🧫️summary.json" with {type:"json"};

const summary=schema.definitions.Policy.const.summary;

test("every case totals and prints as the shared cases say",()=>{
 for(const row of cases.cases){
  const totals=hostsSummaryV1(row.origins,row.records as unknown as HostsSummaryRecordV1[],row.nowMs),want=row.expected;
  expect(totals,row.name).toEqual({workers:want.workers,reporting:want.reporting,silent:want.silent,usedCores:want.usedCores,totalCores:want.totalCores,availableMegabytes:want.availableMegabytes,totalMegabytes:want.totalMegabytes,watts:want.watts});
  expect(hostsSummaryLineV1("en",totals),row.name).toBe(want.en);
  expect(hostsSummaryLineV1("de",totals),row.name).toBe(want.de);
 }
});

test("every case equals the independent Python oracle",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./📇️summary.py",import.meta.url)),fileURLToPath(new URL("./🧫️summary.json",import.meta.url)),fileURLToPath(new URL("../../🧬️schema/🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual({mismatches:[]});
});

test("the summary policy equals what the hosts view reads",()=>{
 expect(summary.hostsSummary).toEqual({origins:HOSTS_POLICY_V1.store.origins,record:"host.json",originPattern:"^g[0-9]+-(server|m[0-9]+)$",liveSeconds:HOSTS_POLICY_V1.freshness.liveSeconds,maximumRecordBytes:HOSTS_POLICY_V1.store.maximumRecordBytes});
 expect(summary.delegatedSections).toEqual(["hosts"]);
 expect(summary.sections).not.toContain("hosts");
});

test("the store of host records answers one line; an empty or missing store answers none",async()=>{
 const store=mkdtempSync(join(tmpdir(),"fleet-hosts-")),now=1_800_000_000_000;
 try{
  const environment={SEMIO_FLEET_STORE_ROOT:store} as NodeJS.ProcessEnv;
  expect(await readHostsSummaryLineV1(store,environment,"en",now)).toBeUndefined();
  for(const [origin,row] of [["g1-m01",cases.cases[0]!.records[0]],["g1-m02",cases.cases[0]!.records[1]],["g1-server",undefined],["scratch",undefined]] as const){
   mkdirSync(join(store,"v1","origins",origin),{recursive:true});
   if(row!==undefined)writeFileSync(join(store,"v1","origins",origin,"host.json"),JSON.stringify({...row,atMs:now-5000}));
  }
  const line=await readHostsSummaryLineV1(store,environment,"de",now);
  expect(line).toContain("Maschinen: 2 von 3 melden (1 still)");
  expect(await readHostsSummaryLineV1(store,{SEMIO_FLEET_STORE_ROOT:join(store,"missing")} as NodeJS.ProcessEnv,"en",now)).toBeUndefined();
 }finally{rmSync(store,{recursive:true,force:true});}
});
