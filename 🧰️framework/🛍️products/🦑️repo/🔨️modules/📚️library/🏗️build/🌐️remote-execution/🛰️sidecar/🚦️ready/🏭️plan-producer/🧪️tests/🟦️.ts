import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import{EventEmitter}from"node:events";
import{PLAN_PRODUCER_POLICY_V1 as P,createPlanProducerV1,planPassNextV1,planProducerChoiceV1,planProducerLineV1,planShapeKeyV1,planWantV1,readPlanWantsV1,readServerPlanPeersV1,realPlanProduceV1,type PlanProducerChoiceV1,type PlanWantV1}from"../🟦️.ts";
import{planCeilingMegabytesV1}from"../../🧮️plan-funding/🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

/** 🏭️ Contract: a plan no worker can fund is produced once by the group server, the best-funded machine: it is a peer through its own memory row, it produces only what its ceiling carries and no ready worker can, one shape at a time under an expiring claim, and never again before the settle time; every rule is validated by an independent Python implementation.
 * @see ../🟦️.ts */
const oracle=(mode:string,payload:unknown)=>{const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),mode,JSON.stringify(payload)],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
const keys=fixture.arguments.map(row=>planShapeKeyV1(row));
const resolve=<T,>(value:T):T=>JSON.parse(JSON.stringify(value).replace(/__KEY(\d)__/gu,(_,index:string)=>keys[Number(index)]!));
const cases=resolve(fixture.cases) as typeof fixture.cases;
const NOW=fixture.now,self="g1-server";

test("shape keys and ceilings equal the oracle",()=>{
 expect(oracle("key",fixture.arguments)).toEqual(keys);
 expect(oracle("ceiling",[0,16384,32768,65447])).toEqual([0,16384,32768,65447].map(planCeilingMegabytesV1));
 expect(planCeilingMegabytesV1(32768),"the group server of 32 GB carries the 7242 MB plan").toBe(8192);
});

test("the pass that follows equals the oracle: a failure ends it, the declared passes complete it",()=>{
 const exits=[[],[0],[0,0],[1],[0,1],[0,0,0],[2,0]];
 expect(oracle("pass",exits)).toEqual(exits.map(row=>planPassNextV1(row)));
 expect(exits.map(row=>planPassNextV1(row))).toEqual(["next","next","done","failed","failed","done","failed"]);
 expect(P.passes).toBe(2);
});

test("the choice of the producer equals the oracle on the named and 100 seeded cases",()=>{
 const expected=oracle("choice",cases) as PlanProducerChoiceV1[];
 cases.forEach((row,index)=>expect(planProducerChoiceV1(row as never),row.name).toEqual(expected[index]));
});

test("the named cases decide as the reading says",()=>{
 const choose=(index:number)=>planProducerChoiceV1(cases[index] as never);
 expect(choose(0)).toMatchObject({action:"produce",neededMegabytes:7242,origins:["g1-m07"]});
 expect(choose(1)).toEqual({action:"idle",reason:"worker-can",unfundable:[]});
 expect(choose(2).action).toBe("produce");
 expect(choose(3)).toMatchObject({action:"idle",reason:"own-ceiling",unfundable:[keys[0]]});
 expect(choose(4)).toMatchObject({action:"idle",reason:"no-wants"});
 expect(choose(5)).toMatchObject({action:"idle",reason:"claimed"});
 expect(choose(6).action).toBe("produce");
 expect(choose(7)).toMatchObject({action:"idle",reason:"settling"});
 expect(choose(8).action).toBe("produce");
 expect(choose(9)).toMatchObject({action:"produce",neededMegabytes:7242,origins:["g1-m03","g1-m07"]});
 expect(choose(10)).toMatchObject({action:"idle",reason:"no-wants"});
});

test("the group server is a peer through its own memory row and no worker is",()=>{
 for(const row of fixture.servers){
  const files=row.files as Record<string,{memory?:unknown;ready?:unknown}>,read=(file:string)=>{const parts=file.split("/"),origin=parts[parts.length-2]!,name=parts[parts.length-1]!,entry=files[origin],value=name==="memory.json"?entry?.memory:name==="ready.json"?entry?.ready:undefined;if(value===undefined)throw Error("absent");return JSON.stringify(value);};
  expect(readServerPlanPeersV1({store:"/s",now:NOW,list:()=>Object.keys(files),read}),row.name).toEqual(row.expected);
 }
});

test("wants are written by a worker and read fresh from the other origins only",()=>{
 const mine=planWantV1({origin:"g1-m07",now:NOW,neededMegabytes:7241.2,arguments:fixture.arguments[0]!}),files:Record<string,string>={"g1-m07":JSON.stringify(mine),"g1-m03":JSON.stringify({...mine,origin:"g1-m03",atMs:NOW-400000}),"g1-m04":JSON.stringify({...mine,origin:"g1-m09"}),"g1-m05":"{","g1-server":JSON.stringify({...mine,origin:"g1-server"})};
 expect(mine).toEqual({version:1,origin:"g1-m07",atMs:NOW,neededMegabytes:7242,arguments:fixture.arguments[0]});
 const read=(file:string)=>{const origin=file.split("/").slice(-2)[0]!;if(files[origin]===undefined)throw Error("absent");return files[origin]!;};
 expect(readPlanWantsV1({store:"/s",self,now:NOW,list:()=>Object.keys(files),read}).map(row=>row.origin)).toEqual(["g1-m07"]);
});

const wanted=(origin:string,args:readonly string[]=fixture.arguments[0]!,need=7242):PlanWantV1=>planWantV1({origin,now:NOW,neededMegabytes:need,arguments:args});
const world=(rows:Record<string,Record<string,unknown>>)=>{
 const files=new Map<string,unknown>();
 for(const[origin,names]of Object.entries(rows))for(const[name,value]of Object.entries(names))files.set(`/s/v1/origins/${origin}/${name}`,value);
 const lines:string[]=[],clock={now:NOW};
 return{files,lines,clock,ports:{store:"/s",origin:self,ceilingMegabytes:8192,now:()=>clock.now,list:()=>[...new Set([...files.keys()].map(file=>file.split("/")[4]!))],read:(file:string)=>{if(!files.has(file))throw Error("absent");return JSON.stringify(files.get(file));},write:(file:string,text:string)=>{files.set(file,JSON.parse(text));},remove:(file:string)=>{files.delete(file);},say:(line:string)=>{lines.push(line);}}};
};

test("one tick produces the wanted plan in two passes, claims while they run, remembers it, and says so in en and de",async()=>{
 const w=world({"g1-m07":{"plan-wanted.json":wanted("g1-m07")}}),calls:string[][]=[],passes:number[]=[],seen:unknown[]=[],controller=new AbortController();
 const producer=createPlanProducerV1({...w.ports,signal:controller.signal,produce:async request=>{calls.push([...request.arguments]);passes.push(request.pass);seen.push(w.files.get("/s/v1/origins/g1-server/plan-claim.json"));return 0;}});
 expect(await producer.tick()).toBe("produced");
 expect(calls,"the same command twice: the first reads and seals, the second offers from a lean process").toEqual([fixture.arguments[0],fixture.arguments[0]]);
 expect(passes).toEqual([1,2]);
 expect(seen.every(row=>(row as {key:string}).key===keys[0])).toBe(true);
 expect(seen[0]).toMatchObject({key:keys[0],atMs:NOW});
 expect(w.files.has("/s/v1/origins/g1-server/plan-claim.json")).toBe(false);
 expect((w.files.get("/s/v1/origins/g1-server/plan-produced.json") as {rows:Record<string,number>}).rows[keys[0]!]).toBe(NOW);
 expect(w.lines.length).toBe(3);
 expect(w.lines[0]).toContain("producing the graph plan");expect(w.lines[0]).toContain("Plan-Erzeuger: erzeugt den Graphplan");
 expect(w.lines[1]).toContain("pass 2 of 2");expect(w.lines[1]).toContain("Durchgang 2 von 2");
 expect(w.lines[2]).toContain("was produced and published");expect(w.lines[2]).toContain("wurde erzeugt und veröffentlicht");
 w.clock.now+=1000;w.files.set("/s/v1/origins/g1-m07/plan-wanted.json",wanted("g1-m07"));
 expect(await producer.tick(),"settling after the production").toBe("idle:settling");
 expect(calls.length,"no third look inside the settle time").toBe(2);
});

test("a failed first pass runs no second pass, a failed second pass is told with its number, and cancellation between the passes stops at once",async()=>{
 const first=world({"g1-m07":{"plan-wanted.json":wanted("g1-m07")}}),firstCalls:number[]=[];
 expect(await createPlanProducerV1({...first.ports,signal:new AbortController().signal,produce:async request=>{firstCalls.push(request.pass);return 4;}}).tick()).toBe("failed");
 expect(firstCalls).toEqual([1]);expect(first.lines[1]).toContain("failed (exit 4)");expect(first.lines[1]).not.toContain("pass");
 const second=world({"g1-m07":{"plan-wanted.json":wanted("g1-m07")}});
 expect(await createPlanProducerV1({...second.ports,signal:new AbortController().signal,produce:async request=>request.pass===1?0:5}).tick()).toBe("failed");
 expect(second.lines[2]).toContain("failed (exit 5 (pass 2))");expect(second.lines[2]).toContain("schlug fehl (exit 5 (pass 2))");
 expect((second.files.get("/s/v1/origins/g1-server/plan-produced.json") as {rows:Record<string,number>}).rows[keys[0]!]).toBe(NOW);
 const stopped=world({"g1-m07":{"plan-wanted.json":wanted("g1-m07")}}),controller=new AbortController(),runs:number[]=[];
 expect(await createPlanProducerV1({...stopped.ports,signal:controller.signal,produce:async request=>{runs.push(request.pass);controller.abort();return 0;}}).tick()).toBe("cancelled");
 expect(runs).toEqual([1]);expect(stopped.files.has("/s/v1/origins/g1-server/plan-produced.json")).toBe(false);
});

test("a failed production is recorded, told, and not repeated within the settle time",async()=>{
 const w=world({"g1-m07":{"plan-wanted.json":wanted("g1-m07")}});
 const producer=createPlanProducerV1({...w.ports,signal:new AbortController().signal,produce:async()=>3});
 expect(await producer.tick()).toBe("failed");
 expect(w.lines[1]).toContain("failed (exit 3)");expect(w.lines[1]).toContain("schlug fehl (exit 3)");
 expect(w.files.has("/s/v1/origins/g1-server/plan-claim.json")).toBe(false);
 expect(await producer.tick()).toBe("idle:settling");
 const thrown=world({"g1-m07":{"plan-wanted.json":wanted("g1-m07")}});
 expect(await createPlanProducerV1({...thrown.ports,signal:new AbortController().signal,produce:async()=>{throw Error("spawn failed");}}).tick()).toBe("failed");
 expect(thrown.lines[1]).toContain("spawn failed");
});

test("cancellation stops the production and leaves no claim and no produced mark",async()=>{
 const w=world({"g1-m07":{"plan-wanted.json":wanted("g1-m07")}}),controller=new AbortController();
 const producer=createPlanProducerV1({...w.ports,signal:controller.signal,produce:request=>new Promise<number>(done=>{request.signal.addEventListener("abort",()=>done(1),{once:true});controller.abort();})});
 expect(await producer.tick()).toBe("cancelled");
 expect(w.files.has("/s/v1/origins/g1-server/plan-claim.json")).toBe(false);
 expect(w.files.has("/s/v1/origins/g1-server/plan-produced.json")).toBe(false);
 expect(w.lines[1]).toContain("was cancelled");expect(w.lines[1]).toContain("wurde abgebrochen");
});

test("a worker that can fund the plan keeps it, an unfundable one is told once, ticks never overlap",async()=>{
 const able=world({"g1-m07":{"plan-wanted.json":wanted("g1-m07")},"g1-m05":{"memory.json":{host:{totalMegabytes:65447}},"ready.json":{ready:true,updatedMs:NOW}}});
 expect(await createPlanProducerV1({...able.ports,signal:new AbortController().signal,produce:async()=>0}).tick()).toBe("idle:worker-can");
 const big=world({"g1-m07":{"plan-wanted.json":wanted("g1-m07",fixture.arguments[0]!,9000)}}),producer=createPlanProducerV1({...big.ports,signal:new AbortController().signal,produce:async()=>0});
 expect(await producer.tick()).toBe("idle:own-ceiling");expect(await producer.tick()).toBe("idle:own-ceiling");
 expect(big.lines.length).toBe(1);expect(big.lines[0]).toContain("no machine of the fleet can produce it");expect(big.lines[0]).toContain("keine Maschine der Flotte");
 let release=()=>{};const gate=new Promise<void>(done=>{release=done;}),slow=world({"g1-m07":{"plan-wanted.json":wanted("g1-m07")}}),running=createPlanProducerV1({...slow.ports,signal:new AbortController().signal,produce:async request=>{if(request.pass===1)await gate;return 0;}}),first=running.tick();
 expect(await running.tick()).toBe("idle:claimed");release();expect(await first).toBe("produced");
});

test("the production port runs the stage as a dry run at the lowest priority under the policy current and stops with the signal",async()=>{
 const runs:{command:string;args:string[];env:Record<string,string|undefined>;cwd:string}[]=[],children:(EventEmitter&{kill():void;killed:boolean})[]=[];
 const fake=((command:string,args:string[],options:{env:Record<string,string|undefined>;cwd:string})=>{runs.push({command,args,env:options.env,cwd:options.cwd});const child=Object.assign(new EventEmitter(),{killed:false,kill(){child.killed=true;child.emit("exit",null);}});children.push(child);return child;}) as never;
 const produce=realPlanProduceV1({repo:"/h/repo",root:"/w",environment:{PATH:"/bin"},spawnProcess:fake}),first=produce({arguments:["run","a:build"],neededMegabytes:1,pass:1,signal:new AbortController().signal});
 children[0]!.emit("exit",0);expect(await first).toBe(0);
 expect(runs[0]).toEqual({command:"/h/repo",args:["run","a:build","--dry-run"],env:{PATH:"/bin",SEMIO_HOST_CAPACITY_PRIORITY:"batch",SEMIO_BUILD_GRAPH_POLICY:"current"},cwd:"/w"});
 const controller=new AbortController(),second=produce({arguments:["run","b:build"],neededMegabytes:1,pass:1,signal:controller.signal});
 controller.abort();expect(await second).toBe(1);expect(children[1]!.killed).toBe(true);
 const failing=produce({arguments:["run","c"],neededMegabytes:1,pass:1,signal:new AbortController().signal});children[2]!.emit("error",Error("ENOENT"));
 await expect(failing).rejects.toThrow("ENOENT");
});

test("the lines name the arguments, the need and the ceiling in both languages",()=>{
 const line=planProducerLineV1("start",{arguments:"run a",needed:7242,ceiling:8192,origins:"g1-m07"});
 expect(line).toBe("plan producer: producing the graph plan of [run a] (7242 MB needed, 8192 MB available here) for the workers g1-m07 / Plan-Erzeuger: erzeugt den Graphplan von [run a] (7242 MB nötig, 8192 MB hier verfügbar) für die Worker g1-m07");
 expect(P.capacityPriority).toBe("batch");
});
