import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {installGrowthResourceV1,sampleInstallGrowthV1,startInstallGrowthV1} from "../🟦️.ts";

/** 📈️ Contract: a silent installer is judged by the growth of its directories, not by its output: the sample counts what an independent walk counts, and only a changed sample becomes activity. */
const scratch=():string=>mkdtempSync(join(tmpdir(),"install-growth-"));
const oracle=(root:string):{entries:number;bytes:number}=>{
 const run=spawnSync("python3",["-I","-c","import os,sys\nn=b=0\nfor d,ds,fs in os.walk(sys.argv[1]):\n n+=len(ds)+len(fs)\n for f in fs:\n  p=os.path.join(d,f)\n  if not os.path.islink(p): b+=os.path.getsize(p)\nprint(n,b)",root],{encoding:"utf8"});
 const [entries,bytes]=run.stdout.trim().split(" ").map(Number);return{entries:entries!,bytes:bytes!};
};

test("the sample equals an independent walk of the same tree",async()=>{
 const root=scratch();
 try{
  mkdirSync(join(root,"a","b"),{recursive:true});mkdirSync(join(root,"c"));
  writeFileSync(join(root,"a","one.txt"),"12345");writeFileSync(join(root,"a","b","two.txt"),"x".repeat(1000));writeFileSync(join(root,"c","three"),"");
  const sample=await sampleInstallGrowthV1([root]),expected=oracle(root);
  expect({entries:sample.entries,bytes:sample.bytes}).toEqual(expected);
  expect(sample.newestMs).toBeGreaterThan(0);
  expect((await sampleInstallGrowthV1([root],{maximumEntries:2})).entries,"bounded by entries").toBe(2);
  expect((await sampleInstallGrowthV1([root],{maximumDepth:1})).entries,"bounded by depth").toBe(2);
  expect((await sampleInstallGrowthV1([join(root,"absent")])).entries,"a missing directory is empty").toBe(0);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("only a changed sample is published, a stalled install publishes nothing, and stop ends the beat",async()=>{
 const seen:string[]=[],timers:(()=>void)[]=[];let sample={entries:1,bytes:10,newestMs:5000};
 const settle=async():Promise<void>=>{await Bun.sleep(5);};
 const growth=startInstallGrowthV1({label:"root",sample:async()=>sample,publish:resource=>{seen.push(resource);},setTimer:run=>{timers.push(run);return timers.length;},clearTimer:()=>{timers.length=0;}});
 await settle();expect(seen).toEqual([installGrowthResourceV1("root",sample)]);
 timers[0]!();await settle();expect(seen.length,"nothing grew").toBe(1);
 sample={entries:2,bytes:30,newestMs:7000};timers[0]!();await settle();expect(seen.length).toBe(2);expect(seen[1]).toBe("dependencies:install:root:2:30:7");
 growth.stop();expect(timers.length).toBe(0);
});
