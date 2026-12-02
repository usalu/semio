/** 🔌️ Contract: the graph read touches the shared fleet store synchronously only while a fresh probe ended `ok`; the worker that froze for over an hour in `readdirSync` of a volume whose opens macOS holds for a consent prompt skips such a store at once.
 * @see ../🧫️fixtures/🔌️gated.json the cases
 * @see ../../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🧪️tests/🟦️.ts the gate itself */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {probeStoreAccessV1,storeAccessWorkerSourceV1} from "../../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🔌️probe/🟦️.ts";
import {createStoreGateV1,STORE_GATE_POLICY_V1} from "../../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {ownerPoolReadFleetV1} from "../../🤝️fleet/🟦️.ts";
import {createOwnerPoolStatusV1,readOwnerPoolStatusV1} from "../../📊️status/🟦️.ts";
import fixture from "../🧫️fixtures/🔌️gated.json" with {type:"json"};

const workers:Record<string,string>={normal:storeAccessWorkerSourceV1,"blocks-after-stat":"self.onmessage=()=>{self.postMessage(\"statted\");};","blocks-at-stat":"self.onmessage=()=>{};"};
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

for(const row of fixture.cases)test(`${row.name}: the gate ends as ${row.access} within the limit and the fleet is ${row.readsFleet?"read":"skipped"}`,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"store-gate-graph-"));scratch.push(directory);
 const store=row.root==="directory"?directory:join(directory,"none");
 if(row.root==="directory"){mkdirSync(join(directory,"v1","origins","m1"),{recursive:true});writeFileSync(join(directory,"v1","origins","m1","pool.json"),JSON.stringify({version:1,role:"puller",origin:"m1",state:"idle",totalMegabytes:16384,grantMegabytes:4915,rssMegabytes:0,updatedMs:Date.now()}));}
 const gate=createStoreGateV1({probe:(root,deadline)=>probeStoreAccessV1(root,deadline,workers[row.worker]),policy:{...STORE_GATE_POLICY_V1,probeDeadlineMilliseconds:fixture.probeDeadlineMilliseconds}}),started=Date.now();
 expect(gate.open(store)).toBe(false);
 expect(await gate.settle(store)).toBe(row.access as never);
 expect(Date.now()-started).toBeLessThan(fixture.limitMilliseconds);
 expect(ownerPoolReadFleetV1(store,gate).map(machine=>machine.origin)).toEqual(row.readsFleet?["m1"]:[]);
 const status=createOwnerPoolStatusV1({store,origin:"m2",role:"puller",gate});status.flush();
 let written=true;try{readFileSync(join(store,"v1","origins","m2","pool.json"));}catch{written=false;}
 expect(written).toBe(row.writesStatus);
 expect(readOwnerPoolStatusV1({store,origin:"m2",gate})!==undefined).toBe(row.writesStatus);
});
