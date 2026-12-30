"""⏱️ Builds half-sets-ask-aside-stage on live's 🧩️half-sets: all senders are asked at once and a pass waits for them 5 s at most; a machine that has not answered is taken up in a later pass and never asked twice at a time."""
import json,os,hashlib,shutil
L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";N="🧰️framework/🛍️products/🦑️repo/🔨️modules/🧩️half-sets/";D=L+"half-sets-ask-aside-stage/";shutil.rmtree(D,ignore_errors=True);B={}
def put(p,*pairs):
    t=old=open(R+N+p,encoding="utf8").read()
    for a,b in pairs:assert t.count(a)==1,(p,t.count(a),a);t=t.replace(a,b)
    q=D+"tree/"+N+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"w",encoding="utf8").write(t);B[N+p]=hashlib.sha256(old.encode()).hexdigest()
put("🧬️schema/🔣️.json",('"askMilliseconds": 45000,','"askMilliseconds": 45000,\n    "waitMilliseconds": 5000,'))
put("🟦️.ts",("/** 🔂️ One look over everything watched. A text is judged once it had a minute to become whole; a half is logged when it is found, when its author is told and when it ends. */\nexport async function halfPassV1(ports:HalfPortsV1,state:HalfStateV1,signal?:AbortSignal):Promise<void>{",'''type HalfAskV1={answers?:ReadonlyMap<string,boolean>;done:Promise<void>};
const asks=new WeakMap<HalfStateV1,Map<string,HalfAskV1>>();

/** 🔂️ One look over everything watched. A text is judged once it had a minute to become whole; a half is logged when it is found, when its author is told and when it ends. The senders are asked side by side and waited for `waitMilliseconds` at most: a machine that stays silent is not asked again meanwhile, its halves are judged in the pass after its answer, and the others do not wait for it. */
export async function halfPassV1(ports:HalfPortsV1,state:HalfStateV1,signal?:AbortSignal,waitMilliseconds:number=P.waitMilliseconds):Promise<void>{'''),
("  const answers=await ports.has(machine,[...new Set(halves.flatMap(open=>open.missing))],signal);\n","  const answers=running.get(machine)?.answers;\n  if(answers===undefined)continue;\n  running.delete(machine);\n"),
(" for(const[machine,halves]of asked){\n",''' const running=asks.get(state)??asks.set(state,new Map()).get(state)!;
 for(const[machine,halves]of asked)if(!running.has(machine)){
  const ask:HalfAskV1={done:Promise.resolve()};running.set(machine,ask);
  ask.done=ports.has(machine,[...new Set(halves.flatMap(open=>open.missing))],signal).catch(()=>new Map<string,boolean>()).then(answers=>{ask.answers=answers;});
 }
 let timer:ReturnType<typeof setTimeout>|undefined;
 await Promise.race([Promise.all([...asked.keys()].map(machine=>running.get(machine)!.done)),new Promise<void>(done=>{timer=setTimeout(done,waitMilliseconds);})]).finally(()=>clearTimeout(timer));
 for(const[machine,halves]of asked){
'''))
t='''
test("a machine that never answers holds nobody up, is asked once, and is judged when it answers",async()=>{
 const w=world(),asked:string[]=[];let answer:((value:ReadonlyMap<string,boolean>)=>void)|undefined;w.held.add("s/new.ts");
 const ports=(now:number):HalfPortsV1=>({...w.port(now),has:(machine,paths,signal)=>{asked.push(machine);return machine==="g1-m03"?new Promise(done=>{answer=done;}):w.port(now).has(machine,paths,signal);}});
 w.take(CLOCK,w.event("g1-m03","s/slow.ts",A,CLOCK,B),w.event("g1-m21","s/a.ts",A,CLOCK,B));
 await halfPassV1(ports(CLOCK+61_000),w.state,undefined,20);
 expect([w.states(),asked.sort()]).toEqual([[["s/a.ts","half","held",61]],["g1-m03","g1-m21"]]);
 await halfPassV1(ports(CLOCK+2*MINUTE),w.state,undefined,20);
 expect([w.rows.length,asked]).toEqual([1,["g1-m03","g1-m21"]]);
 answer!(new Map([["s/new.ts",true]]));await Bun.sleep(1);
 await halfPassV1(ports(CLOCK+3*MINUTE),w.state,undefined,20);
 expect([w.states().slice(1),asked]).toEqual([[["s/slow.ts","half","held",180]],["g1-m03","g1-m21"]]);
});

test("an answer that fails counts as no answer and the machine is asked again later",async()=>{
 const w=world();let asked=0;
 const ports=(now:number):HalfPortsV1=>({...w.port(now),has:async()=>{asked++;throw new Error("closed");}});
 w.take(CLOCK,w.event("g1-m21","s/a.ts",A,CLOCK,B));
 await halfPassV1(ports(CLOCK+61_000),w.state,undefined,20);
 expect([w.states(),asked]).toEqual([[["s/a.ts","half","unknown",61]],1]);
 await halfPassV1(ports(CLOCK+6*MINUTE),w.state,undefined,20);
 expect(asked).toBe(2);
});
'''
a='\nconst checkout=(originId:string)';put("🧪️tests/🟦️.test.ts",(a,t+a))
json.dump({"version":1,"id":"half-sets-ask-aside","lane":"agent","title":"A silent machine no longer holds up the look for half-sent changes","after":[],"bases":B,"deletes":[]},open(D+"stage.json","w"),ensure_ascii=False,indent=1);print(len(B),"files")
