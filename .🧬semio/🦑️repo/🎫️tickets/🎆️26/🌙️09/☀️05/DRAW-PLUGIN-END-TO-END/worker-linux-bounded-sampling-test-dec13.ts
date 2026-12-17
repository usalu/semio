
test("Linux process and footprint probes keep a bounded number of reads in flight",async()=>{
 const pids=Array.from({length:513},(_,index)=>String(index+1));
 let running=0,peak=0,statusReads=0,footprintReads=0;
 const read=async(path:string)=>{
  running++;peak=Math.max(peak,running);
  await new Promise<void>(resolve=>setImmediate(resolve));
  running--;
  const pid=Number(path.split("/")[2]);
  if(path.endsWith("/status")){
   statusReads++;
   if(pid%83===0)return null;
   return `PPid: ${pid===1?0:1}\nVmRSS: 5120 kB\n`;
  }
  footprintReads++;
  if(pid%11===0)return null;
  return "Pss: 2048 kB\nSwapPss: 0 kB\n";
 };
 const ignored=async()=>{throw Error("unexpected command");};
 const measured=await observeDescendantsMegabytesV1(1,ignored,"linux",{list:async()=>[...pids,"not-process"],read});
 expect(peak).toBe(16);
 expect(statusReads).toBe(pids.length);
 const reference=Bun.spawnSync([python,"-I","-c","import json;p=[i for i in range(2,514) if i%83];print(json.dumps([len(p), sum(5 if i%11==0 else 2 for i in p)]))"]);
 expect(reference.exitCode).toBe(0);
 expect([footprintReads,measured]).toEqual(JSON.parse(new TextDecoder().decode(reference.stdout)));
});
