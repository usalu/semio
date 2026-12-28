import {expect,test} from "bun:test";
import {join} from "node:path";
import {leftoverProbesV1,realLaunchdReadyV1} from "./🟦️.ts";
import fixture from "./🔣️.json";

const listing=fixture.listing.join("\n"),alive=(pid:number):boolean=>fixture.living.includes(pid);

test("real launchd is asked only with SEMIO_REAL_LAUNCHD_TESTS=1, and then the probes of gone runs are removed first",()=>{
 for(const row of fixture.cases){
  const calls:string[]=[],said:string[]=[];
  const ready=realLaunchdReadyV1({environment:row.value===null?{}:{SEMIO_REAL_LAUNCHD_TESTS:row.value},platform:row.platform,uid:fixture.uid,own:fixture.own,alive,say:line=>said.push(line),launchctl:(...args)=>{calls.push(args.join(" "));return {status:0,stdout:args[0]==="list"?listing:""};}});
  expect([ready,calls,said.length],row.name).toEqual([row.ready,row.calls,row.said?1:0]);
 }
});

test("the leftovers are the probes of processes that are gone, as python re finds them too",()=>{
 const oracle=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")]);
 expect(oracle.exitCode,oracle.stderr.toString()).toBe(0);
 expect(leftoverProbesV1(listing,fixture.own,alive)).toEqual(fixture.leftovers);
 expect(JSON.parse(oracle.stdout.toString())).toEqual(fixture.leftovers);
});
