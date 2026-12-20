/** 🧟️ Contract: a state root of the machine is removed only when nothing names it and nothing wrote below it for the declared age; the decision table equals an independent Python model.
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {ORPHAN_STATE_ROOT_POLICY_V1,orphanStateRootLineV1,orphanStateRootVerdictV1,realOrphanStateRootPortsV1,removeOrphanStateTreeV1,sweepOrphanStateRootsV1} from "../🟦️.ts";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3",minimum=schema.policy.minimumAgeMilliseconds,counts=[null,0,1],bools=[false,true];
const facts=bools.flatMap(own=>bools.flatMap(table=>bools.flatMap(referenced=>[null,0,3].flatMap(links=>counts.flatMap(pointers=>[0,1].flatMap(leases=>[0,minimum-1,minimum].map(ageMs=>({own,table,referenced,links,pointers,leases,ageMs}))))))));

test("the policy equals the schema",()=>{expect(ORPHAN_STATE_ROOT_POLICY_V1).toEqual(schema.policy);});

test("the decision table equals an independent Python model on every combination",()=>{
 const model=`import json,sys
minimum=int(sys.argv[1])
def verdict(f):
    if f["own"]: return ["keep","own"]
    if not f["table"]: return ["keep","table-unknown"]
    if f["referenced"]: return ["keep","referenced"]
    if f["links"] is None or f["pointers"] is None or f["leases"] is None: return ["keep","consumers-unknown"]
    if f["links"]>0: return ["keep","linked"]
    if f["pointers"]>0: return ["keep","pointed"]
    if f["leases"]>0: return ["keep","leased"]
    if f["ageMs"]<minimum: return ["keep","young"]
    return ["remove","stale"]
print(json.dumps([verdict(row) for row in json.load(sys.stdin)]))
`;
 const run=spawnSync(python,["-I","-c",model,String(minimum)],{input:JSON.stringify(facts),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as string[][];
 expect(facts.length).toBe(432);
 facts.forEach((row,index)=>{const verdict=orphanStateRootVerdictV1(row);expect([verdict.action,verdict.reason],JSON.stringify(row)).toEqual(expected[index]);});
});

test.skipIf(process.platform==="win32")("retirement waits for sealed directory removal and preserves link targets",async()=>{
 const scratch=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!scratch)throw Error("Ticket scratch required");const base=mkdtempSync(join(scratch,"orphan-")),root=join(base,"deadbeef"),outside=join(base,"outside");
 try{mkdirSync(root);mkdirSync(join(root,"sealed"));writeFileSync(join(root,"sealed","data"),"x");writeFileSync(outside,"safe");symlinkSync(outside,join(root,"sealed","link"));chmodSync(join(root,"sealed"),0o500);const ports=realOrphanStateRootPortsV1({home:base});await ports.remove(root);expect(existsSync(root)).toBe(false);expect(readFileSync(outside,"utf8")).toBe("safe");expect((await Promise.resolve(ports.trash(base,schema.policy.trashPrefix,0))).length).toBe(0);}finally{rmSync(base,{recursive:true,force:true});}
});

test("asynchronous retirement failure is reported rather than removed",async()=>{
 const ports={bases:()=>[{base:"/fixture",pattern:"^deadbeef$",depth:null}],roots:()=>["deadbeef"],commands:async()=>[],consumers:()=>({links:0,pointers:0,leases:0}),newestWrite:()=>0,remove:async()=>{throw Error("denied");},trash:()=>[],purge:()=>{},own:()=>undefined,now:()=>minimum+1};
 const rows=await sweepOrphanStateRootsV1(ports,{dryRun:false});expect(rows).toEqual([{root:"/fixture/deadbeef",result:"failed",reason:"denied"}]);expect(orphanStateRootLineV1(rows[0]!,"en")).toBe("Orphan state retirement failed at /fixture/deadbeef: denied");
});

test("an owned quarantined directory is removed before completion",async()=>{
 const scratch=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!scratch)throw Error("Ticket scratch required");const base=mkdtempSync(join(scratch,"orphan-")),root=join(base,"deadbeef");
 try{mkdirSync(root);writeFileSync(join(root,"data"),"x");await realOrphanStateRootPortsV1({home:base}).remove(root);expect(existsSync(root)).toBe(false);expect(realOrphanStateRootPortsV1({home:base}).trash(base,schema.policy.trashPrefix,0)).toEqual([]);}finally{rmSync(base,{recursive:true,force:true});}
});

test("failed leftover purge is reported and cancellation propagates",async()=>{
 const controller=new AbortController(),ports={bases:()=>[{base:"/fixture",pattern:"^never$",depth:null}],roots:()=>[],commands:async()=>[],consumers:()=>({links:0,pointers:0,leases:0}),newestWrite:()=>0,remove:()=>{},trash:()=>["/fixture/trash"],purge:async()=>{throw Error("purge denied");},own:()=>undefined,now:()=>minimum+1};
 expect(await sweepOrphanStateRootsV1(ports,{dryRun:false})).toEqual([{root:"/fixture/trash",result:"failed",reason:"purge denied"}]);
 const reason=Error("cancelled");controller.abort(reason);await expect(sweepOrphanStateRootsV1(ports,{dryRun:false,signal:controller.signal})).rejects.toBe(reason);
});

test.skipIf(process.platform==="win32")("a linked root and a recently quarantined tree stay untouched",async()=>{
 const scratch=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!scratch)throw Error("Ticket scratch required");const base=mkdtempSync(join(scratch,"orphan-")),target=join(base,"target"),link=join(base,"link"),fresh=join(base,schema.policy.trashPrefix+"deadbeef-"+Date.now());
 try{mkdirSync(target);writeFileSync(join(target,"data"),"safe");symlinkSync(target,link);mkdirSync(fresh);await expect(removeOrphanStateTreeV1(link)).rejects.toThrow("unmounted orphan");expect(readFileSync(join(target,"data"),"utf8")).toBe("safe");expect(realOrphanStateRootPortsV1({home:base}).trash(base,schema.policy.trashPrefix,1)).toEqual([]);}finally{rmSync(base,{recursive:true,force:true});}
});
