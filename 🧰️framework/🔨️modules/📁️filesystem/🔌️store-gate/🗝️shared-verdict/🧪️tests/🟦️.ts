/** 🗝️ Contract: a refusal of the store that one process wrote is adopted by the others for a few seconds, so one machine probes a store that does not answer once, and an `ok` is never adopted, because the consent of a network volume belongs to the process that asks.
 * @see ./🧫️fixtures/../🔣️.json the cases
 * @see ./🐍️.py the independent oracle */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createStoreGateV1,STORE_GATE_POLICY_V1} from "../../🟦️.ts";
import {fileSharedVerdictPortV1,sharedVerdictAdoptableV1,sharedVerdictFileNameV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test("the limit of the policy is the fixture limit",()=>{expect(STORE_GATE_POLICY_V1.sharedVerdictMilliseconds).toBe(fixture.sharedVerdictMilliseconds);});
for(const row of fixture.fileNames)test(`the file of ${row.store} is ${row.file}`,()=>{expect(sharedVerdictFileNameV1(row.store)).toBe(row.file);});
for(const row of fixture.adoption)test(row.name,()=>{expect(sharedVerdictAdoptableV1({access:row.access,atMs:1000-row.ageMilliseconds},1000)).toBe(row.adopted);});

test("a second process adopts the verdict of the first and never probes",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"store-verdict-"));scratch.push(directory);
 let probes=0,clock=1000;
 const make=()=>createStoreGateV1({probe:async()=>{probes++;return "stalled";},now:()=>clock,shared:fileSharedVerdictPortV1(directory)});
 expect(await make().settle("/store/x")).toBe("stalled");
 clock=1000+fixture.sharedVerdictMilliseconds-1;
 expect(await make().settle("/store/x")).toBe("stalled");
 expect(probes).toBe(1);
 clock=1000+fixture.sharedVerdictMilliseconds;
 expect(await make().settle("/store/x")).toBe("stalled");
 expect(probes).toBe(2);
});

test("an ok of another process is never adopted: the process probes the store itself",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"store-verdict-"));scratch.push(directory);
 let probes=0;
 const make=(answer:"ok"|"waiting-for-consent")=>createStoreGateV1({probe:async()=>{probes++;return answer;},now:()=>1000,shared:fileSharedVerdictPortV1(directory)});
 expect(await make("ok").settle("/store/y")).toBe("ok");
 const neighbour=make("waiting-for-consent");
 expect(await neighbour.settle("/store/y")).toBe("waiting-for-consent");
 expect(neighbour.open("/store/y")).toBe(false);
 expect(probes).toBe(2);
});

test("a damaged or foreign verdict file is ignored",()=>{
 const directory=mkdtempSync(join(tmpdir(),"store-verdict-"));scratch.push(directory);
 const port=fileSharedVerdictPortV1(directory);
 expect(port.read("/store/none")).toBeUndefined();
 port.write("/store/a",{access:"ok",atMs:5});
 expect(port.read("/store/a")).toEqual({access:"ok",atMs:5});
 expect(port.read("/store/a/")).toBeUndefined();
});
