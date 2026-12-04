/** 🩹️ Law: a gate that crashes with a half-edited module of the running implementation (a peer moved an export between the image of this process and the gate that loaded it) is never a refusal of the stage: the error leaves the gates so the front door restarts the landing with a new snapshot, while an ordinary crash of a check stays a red gate. */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readLandPolicyV1,type LandChangesetV1} from "../../🟦️.ts";
import {landRunGatesV1} from "../../🔬️gates/🟦️.ts";

const changeset:LandChangesetV1={stage:{version:1,id:"half",lane:"T1",title:"half",bases:{},deletes:[]},entries:[{path:"lib/🧪️tests/a.ts",op:"delete",base:"1".repeat(64),after:null,area:"none"}],bytes:new Map()};
const run=async(crash:Error)=>{
 const scratch=mkdtempSync(join(tmpdir(),"semio-half-edited-gate-"));
 try{return await landRunGatesV1({root:scratch,overlay:scratch,cacheDirectory:join(scratch,"cache"),changeset,language:"en",bench:false},{tests:async()=>{throw crash;},typecheck:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]}),notice:()=>{},now:()=>0},readLandPolicyV1());}
 finally{rmSync(scratch,{recursive:true,force:true});}
};

test("a link error of a half-edited module of the implementation leaves the gates instead of refusing the stage",async()=>{
 const link=Object.assign(new SyntaxError("Export named 'testFileSuiteMembershipV1' not found in module '/live/🔬️test-file/🟦️.ts'."),{});
 await expect(run(link)).rejects.toBe(link);
});

test("an ordinary crash of a check stays a red gate with its message",async()=>{
 const rows=await run(new Error("boom of the check"));
 const failed=rows.filter(row=>row.status==="failed");
 expect(failed.length).toBeGreaterThan(0);
 expect(failed[0]!.detail.join("\n")).toContain("boom of the check");
});
