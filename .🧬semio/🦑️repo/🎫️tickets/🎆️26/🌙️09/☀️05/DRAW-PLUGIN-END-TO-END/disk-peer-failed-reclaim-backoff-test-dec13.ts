
test("hard host failures back off while collectable data stays unchanged",async()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const};
 let at=0,fingerprint="empty";
 const starts:number[]=[],cooldowns:number[]=[];
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,
  facts:()=>({partition:"/",totalBytes:1000*G,freeBytes:G}),
  collectable:()=>fingerprint,now:()=>at,override:()=>({source:"default"}),
  lease:()=>()=>undefined,write:()=>{},publish:()=>{},
  run:async()=>{starts.push(at);return{exitCode:1};}});
 const tick=async(time:number)=>{at=time;controller.tick("enforce");await new Promise<void>(resolve=>setImmediate(resolve));};
 for(let index=0,due=0;index<9;index++){
  await tick(due);
  const state=controller.state(),next=state.gc.nextMs!;
  expect(state.last?.outcome).toBe("failed");
  expect(state.stuck).toBeUndefined();
  cooldowns.push(next-due);
  await tick(next-1);
  expect(starts).toHaveLength(index+1);
  due=next;
 }
 const oracle=spawnSync("python3",["-I","-c","import json;print(json.dumps([min(300000,15000<<k) for k in range(9)]))"],{encoding:"utf8"});
 expect(oracle.status).toBe(0);
 expect(cooldowns).toEqual(JSON.parse(oracle.stdout));
 fingerprint="new-collectable-item";
 await tick(starts.at(-1)!+15000);
 expect(starts).toHaveLength(10);
 expect(controller.state().gc.nextMs!-at).toBe(15000);
 await controller.stop();
});