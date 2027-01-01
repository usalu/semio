"""🐢️ The trial the coordinating session asked for: three commands in a row whose start takes longer than an offer lives (really 120 s, nothing shortened or taken away by hand), each with another request that waits for the same memory meanwhile. Shows per command: how long the other one was held up, whether the command stood at its old place, whether it stayed in the queue, whether it ran, and the most memory booked at once of the 1,036,288 MB a request may have. Writes the trial beside the chain test of the copy turn-9 and runs it with the filled list under the strict lock; puts both back. usage, from the checkout root: python3 -I outside/three-times-too-late.py"""
import os,shutil,subprocess
O=os.path.dirname(os.path.abspath(__file__))+"/";M=os.path.expanduser("~/.local/share/semio/bounded-mirrors/turn-9/");G="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚶️outside/🔣️.json";D="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🚶️outside/🧪️tests/🟦️.ts"
t=open(O+"door.test.ts",encoding="utf8").read();head=t[:t.index('test.skipIf(on)("switched off')]
trial=head+'''
for(const turn of [1,2,3])test(`start ${turn} takes longer than an offer lives`,async()=>{
 const world=chain(scratch(),false,true);await world.hold();const{child,said}=world.start();let booked=0;
 const look=setInterval(()=>{try{booked=Math.max(booked,world.folder("grants").reduce((sum,file)=>{try{return sum+((world.rowOf("grants",file) as unknown as {reservedMegabytes:number}).reservedMegabytes??0);}catch{return sum;}},0));}catch{}},100);
 try{
  await until(()=>outside(child.pid!)&&world.folder("queue").length===1,120000,"outside; "+said());const arrived=world.rowOf("queue",world.folder("queue")[0]!).arrivedAtMs;
  world.release();await until(()=>world.rows().some(row=>row.step==="back"),60000,"back; "+said());
  const offeredAt=Date.now(),other=world.hold(1035900);await other;const heldUp=(Date.now()-offeredAt)/1000;
  world.goOn();await until(()=>world.folder("queue").length===1,60000,"queues again; "+said());const place=world.rowOf("queue",world.folder("queue")[0]!).arrivedAtMs;
  await Bun.sleep(policy.leaveAfterMilliseconds+4000);const stays=!outside(child.pid!)&&world.folder("queue").length===1;world.release();await until(()=>child.exitCode!==null,90000,"end; "+said());
  const runs=world.rows().filter(row=>row.step==="runs").length;console.log(`TURN ${turn}: the other request got the memory ${heldUp.toFixed(0)} s after the offer; old place ${place===arrived}; stays in the queue ${stays}; ran ${runs} time(s), exit ${child.exitCode}; at most ${booked} MB booked at once; left over: ${world.folder("queue").length} waiting, ${world.folder("grants").length} granted`);
  expect([place===arrived,stays,runs,child.exitCode,booked<=1036288]).toEqual([true,true,1,7,true]);expect(heldUp).toBeLessThan(policy.offerMilliseconds/1000+15);expect([world.folder("queue"),world.folder("grants")]).toEqual([[],[]]);
 }finally{clearInterval(look);world.release();}
},400000);
'''
try:
    shutil.copyfile(O+"policy-filled.json",M+G);open(M+D,"w",encoding="utf8").write(trial);r=subprocess.run([O+"under-the-lock.sh",D],capture_output=True,text=True,errors="replace",env={**os.environ,"LOCK_MINUTES":"16","LOCK_LOG":"too-late"});print(r.stdout[-6000:],r.stderr[-1500:])
finally:shutil.copyfile(O+"door.test.ts",M+D);shutil.copyfile(O+"policy.json",M+G)
