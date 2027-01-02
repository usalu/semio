import { expect,test } from "bun:test";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
const generated=new URL("./🗑️generated/",import.meta.url);
const load=async()=>{
  const base=new URL("schedule-outline-disabled-post-epoch/",generated);
  const review=JSON.parse(readFileSync(new URL("review.json",base),"utf8"));
  const row=review.changes.find((x:any)=>x.path.endsWith("🧱️worker-wire/🪟️mount/🟦️.ts"));
  let wire=readFileSync(new URL(row.after,base),"utf8");
  expect(Bun.SHA256.hash(wire,"hex")).toBe(row.after);
  const root=JSON.parse(readFileSync(new URL("bim-candidate-source-1625.json",generated),"utf8")).root;
  const patch=pathToFileURL(root+"/🧰️framework/🔨️modules/🌐️browser-bundle/🩹️patch-handoff/🟦️.ts").href;
  wire=wire.replace("../../../🌐️browser-bundle/🩹️patch-handoff/🟦️.ts",patch);
  const url="data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(wire)).toString("base64");
  const dir=new URL("bim-challenge-reoffers-stage/",generated), staged=JSON.parse(readFileSync(new URL("review.json",dir),"utf8"));
  let source=readFileSync(new URL(staged.changes[0].after,dir),"utf8");
  expect(Bun.SHA256.hash(source,"hex")).toBe(staged.changes[0].after);
  source=source.replace("../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts",url);
  const output=await import("data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(source)).toString("base64"));
  return {...output,...await import(url)};
};
class Clock {
  next=0; queue=new Map<number,()=>void>();
  set=(fn:()=>void,_ms:number)=>{const id=++this.next;this.queue.set(id,fn);return id};
  clear=(id:number)=>{this.queue.delete(id)};
  step(){const row=this.queue.entries().next().value;if(row){this.queue.delete(row[0]);row[1]()}}
}
const mount={session:"session",sequence:1,type:"mount",windowId:"w",kind:"outline",incarnation:"one"} as const;
const binding={scope:{spaceId:"s",documentId:"d"},clientInstanceId:"c",verifiedSurfaceId:"v",activationGeneration:"1",instanceId:3,receipt:[1,3,7,1],mount,surface:"w",revision:7};
test("lost offer, acknowledgement and confirmation recover by bounded identical reoffers",async()=>{
  const {MountReceiver,MountPaintChallenges,MountChallengeReoffers}=await load();
  const child={},token={},clock=new Clock(),receiver=new MountReceiver("session",async()=>{});
  await receiver.receive(mount);
  const authority=new MountPaintChallenges(receiver,()=>true), challenge=authority.issue(binding)!;
  const sent:any[]=[], ends:any[]=[];
  const retries=new MountChallengeReoffers(child,()=>true,authority,(v:any)=>sent.push(v),(x:any)=>ends.push(x),clock,3,10);
  expect(retries.start(child,token,challenge)).toBe(true);
  expect(sent).toEqual([challenge]);
  expect(retries.start(child,token,challenge)).toBe(true);
  expect(sent).toHaveLength(1);
  clock.step();
  expect(sent).toEqual([challenge,challenge]);
  const ack={...challenge,kind:"browser-actor-mount-paint-challenge-ack"};
  const confirmed={...challenge,kind:"browser-actor-mount-paint-challenge-confirmed"};
  expect(retries.acknowledge(child,ack)).toEqual(confirmed);
  clock.step();
  expect(sent).toHaveLength(3);
  expect(retries.acknowledge(child,ack)).toEqual(confirmed);
  clock.step();
  expect(ends).toEqual([{token,challenge,acknowledged:true,reason:"exhausted"}]);
  expect(retries.acknowledge(child,ack)).toBeNull();
  expect(clock.queue.size).toBe(0);
  expect(retries.start(child,token,challenge)).toBe(false);
});
test("stale mount, refresh, conflicting or foreign acknowledgements fail closed",async()=>{
  const {MountReceiver,MountPaintChallenges,MountChallengeReoffers}=await load();
  const child={},token={},clock=new Clock(),receiver=new MountReceiver("session",async()=>{});await receiver.receive(mount);
  const authority=new MountPaintChallenges(receiver,()=>true), challenge=authority.issue(binding)!;
  let live=true;const sent:any[]=[],ends:any[]=[];
  const retries=new MountChallengeReoffers(child,(_:any,__:any,c:any)=>live&&receiver.current(c.surface)?.incarnation===c.mount.incarnation,authority,(v:any)=>sent.push(v),(x:any)=>ends.push(x),clock,3,10,1);
  expect(retries.start(child,token,challenge)).toBe(true);
  expect(retries.start(child,{},challenge)).toBe(false);
  const ack={...challenge,kind:"browser-actor-mount-paint-challenge-ack"};
  expect(retries.acknowledge({},ack)).toBeNull();
  expect(retries.acknowledge(child,{...ack,challenge:"9"})).toBeNull();
  expect(receiver.admits(mount,7)).toBe(false);
  live=false;
  expect(retries.acknowledge(child,ack)).toBeNull();
  clock.step();
  expect(sent).toHaveLength(1);
  expect(ends[0].reason).toBe("retired");
  live=true;
  const next={...mount,sequence:3,incarnation:"two"};
  await receiver.receive({...mount,type:"close",sequence:2});await receiver.receive(next);
  expect(retries.start(child,{},challenge)).toBe(false);
  expect(retries.acknowledge(child,ack)).toBeNull();
});
test("exact token discard, mount retire and owner close cancel timers",async()=>{
  const {MountReceiver,MountPaintChallenges,MountChallengeReoffers}=await load();
  const child={},token={},clock=new Clock(),receiver=new MountReceiver("session",async()=>{});await receiver.receive(mount);
  const challenge=new MountPaintChallenges(receiver,()=>true).issue(binding)!;
  const ends:any[]=[];const retries=new MountChallengeReoffers(child,()=>true,{acknowledge:()=>null},()=>{},(x:any)=>ends.push(x),clock,3,10,1);
  expect(retries.start(child,token,challenge)).toBe(true);
  retries.discard({},token);expect(clock.queue.size).toBe(1);
  retries.discard(child,{});expect(clock.queue.size).toBe(1);
  retries.retire(child,{...mount,incarnation:"other"});expect(clock.queue.size).toBe(1);
  retries.discard(child,token);expect(clock.queue.size).toBe(0);
  expect(retries.start(child,{},challenge)).toBe(true);
  retries.retire(child,mount);expect(clock.queue.size).toBe(0);
  expect(retries.start(child,{},challenge)).toBe(true);
  retries.close();expect(clock.queue.size).toBe(0);
  expect(retries.start(child,{},challenge)).toBe(false);
});

test("language-independent exact challenge vectors",async()=>{
  const {MountReceiver,MountPaintChallenges,MountChallengeReoffers}=await load();
  const vectors=JSON.parse(readFileSync(new URL("./bim-challenge-reoffers.vectors.json",import.meta.url),"utf8"));
  for(const v of vectors){
    const child={},token={},clock=new Clock(),receiver=new MountReceiver("session",async()=>{});await receiver.receive(mount);
    const authority=new MountPaintChallenges(receiver,()=>true),challenge=authority.issue(binding)!;
    const retries=new MountChallengeReoffers(child,()=>true,authority,()=>{},()=>{},clock,1,10);
    expect(retries.start(child,token,challenge)).toBe(true);
    const ack={...challenge,kind:"browser-actor-mount-paint-challenge-ack",challenge:v.challenge,receipt:v.receipt,revision:v.revision,mount:{...mount,incarnation:v.incarnation}};
    expect(retries.acknowledge(child,ack)!==null).toBe(v.valid);
    retries.close();
  }
});
test("send exceptions consume bounded attempts and cannot loop indefinitely",async()=>{
  const {MountReceiver,MountPaintChallenges,MountChallengeReoffers}=await load();
  const child={},token={},clock=new Clock(),receiver=new MountReceiver("session",async()=>{});await receiver.receive(mount);
  const authority=new MountPaintChallenges(receiver,()=>true),challenge=authority.issue(binding)!;
  let calls=0;const ends:any[]=[];
  const retries=new MountChallengeReoffers(child,()=>true,authority,()=>{calls++;throw Error("transport")},(end:any)=>ends.push(end),clock,2,10);
  expect(retries.start(child,token,challenge)).toBe(true);
  clock.step();clock.step();
  expect(calls).toBe(2);expect(ends[0].reason).toBe("exhausted");
  expect(retries.start(child,token,challenge)).toBe(false);
});
test("SQLite independently checks exact retry challenge binding",async()=>{
  const {Database}=await import("bun:sqlite");const db=new Database(":memory:");
  const row=db.query("SELECT ? = ? AND ? = ? AND ? = ? AND ? = ? AS exact");
  expect(row.get("1","1","[1,3,7,1]","[1,3,7,1]",7,7,"one","one")).toEqual({exact:1});
  expect(row.get("1","2","[1,3,7,1]","[1,3,7,1]",7,7,"one","one")).toEqual({exact:0});
  expect(row.get("1","1","[1,3,7,1]","[1,3,7,1]",7,7,"one","two")).toEqual({exact:0});db.close();
});

test("timer refusal ends and spends the exact retry token",async()=>{
  const {MountReceiver,MountPaintChallenges,MountChallengeReoffers}=await load();
  const child={},token={},receiver=new MountReceiver("session",async()=>{});await receiver.receive(mount);
  const authority=new MountPaintChallenges(receiver,()=>true),challenge=authority.issue(binding)!;
  const ends:any[]=[];const timer={set:()=>{throw Error("unavailable")},clear:()=>{}};
  const retries=new MountChallengeReoffers(child,()=>true,authority,()=>{},(end:any)=>ends.push(end),timer,2,10);
  expect(retries.start(child,token,challenge)).toBe(false);
  expect(ends[0].reason).toBe("exhausted");
  expect(retries.start(child,token,challenge)).toBe(false);
});
