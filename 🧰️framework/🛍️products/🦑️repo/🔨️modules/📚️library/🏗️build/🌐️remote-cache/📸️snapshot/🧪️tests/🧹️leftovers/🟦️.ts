import {expect,test} from "bun:test";
import {mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {REMOTE_CACHE_SNAPSHOT_POLICY_V1,sweepRemoteCacheLeftoversV1} from "../../🟦️.ts";

test("a temporary file goes when its writer is gone or silent too long, everything else stays",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"snapshot-leftovers-")),now=Date.now(),old=(now-REMOTE_CACHE_SNAPSHOT_POLICY_V1.leftoverMilliseconds-1000)/1000;
 try{
  for(const name of ["index.snapshot.jsonl","index.snapshot.jsonl.11.tmp","index.snapshot.jsonl.22.tmp","index.snapshot.jsonl.33.tmp","ledger.json.11.measure.tmp","notes.tmp"])writeFileSync(join(directory,name),"1234");
  utimesSync(join(directory,"index.snapshot.jsonl.33.tmp"),old,old);
  expect(await sweepRemoteCacheLeftoversV1(directory,pid=>pid!==11,now)).toBe(12);
  expect(readdirSync(directory).sort()).toEqual(["index.snapshot.jsonl","index.snapshot.jsonl.22.tmp","notes.tmp"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
