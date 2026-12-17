
test("hard host reclaim retries back off after failure or futility with stable pressure",async()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const};
 let at=0,free=G,exitCode=1,requested=0;
 const starts:number[]=[],cooldowns:number[]=[];
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,
  facts:()=>({partition:"/",totalBytes:1000*G,freeBytes:free}),
  relief:{scope:()=>"/",pending:()=>requested},now:()=>at,override:()=>({source:"default"}),
  lease:()=>()=>undefined,write:()=>{},publish:()=>{},
  run:async()=>{starts.push(at);return{exitCode};}});
 const tick=async(time:number)=>{at=time;controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve));};
 for(let index=0,due=0;index<9;index++){
  await tick(due);
  const next=controller.state().gc.nextMs!;
  expect(controller.state().last?.outcome).toBe(index%2===0?"failed":"futile");
  cooldowns.push(next-due);
  exitCode=1-exitCode;
  requested=30*G;
  await tick(next-1);
  expect(starts).toHaveLength(index+1);
  due=next;
 }
 const oracle=spawnSync("python3",["-I","-c","import json;print(json.dumps([min(300000,15000<<k) for k in range(9)]))"],{encoding:"utf8"});
 expect(oracle.status).toBe(0);
 expect(cooldowns).toEqual(JSON.parse(oracle.stdout));
 free=G/2;
 await tick(starts.at(-1)!+15000);
 expect(starts).toHaveLength(10);
 expect(controller.state().gc.nextMs!-at).toBe(15000);
 await controller.stop();
});