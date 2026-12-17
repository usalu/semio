import{expect,test}from"bun:test";
import Ajv from"ajv";
import{spawnSync}from"node:child_process";
import{createHash}from"node:crypto";
import{join}from"node:path";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import policy from"../🔣️.json"with{type:"json"};
import{DaemonRefusedErrorV1,createDaemonClientsV1,daemonEndpointsV1,daemonLanguagesV1,daemonPolicyV1,daemonTagV1,planDaemonHandoverV1,planDaemonMemoryV1,renderDaemonPlanV1,validateDaemonDocumentV1,type DaemonMemoryInputV1}from"../🟦️.ts";

const ajv=new Ajv({strict:false,allowUnionTypes:true}),validator=(name:string)=>ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${name}`});
const PYTHON=process.platform==="win32"?"python":"python3",ORACLE=join(import.meta.dir,"🐍️oracle.py");
const MiB=1<<20;
const oracle=(input:{tags?:unknown[];endpoints?:unknown[];plans?:unknown[];handovers?:unknown[]}):{tags:string[];endpoints:Array<{tag:string;endpoint:string|null}>;plans:unknown[];handovers:unknown[]}=>{
 const run=spawnSync(PYTHON,["-I",ORACLE],{input:JSON.stringify({policy,tags:[],endpoints:[],plans:[],handovers:[],...input}),encoding:"utf8"});
 if(run.status!==0)throw Error("oracle failed: "+run.stderr);
 return JSON.parse(run.stdout);
};
const random=(seed:number)=>{let state=seed;return(limit:number)=>{state=(state*1103515245+12345)&0x7fffffff;return state%limit;};};
const inputs=(count:number):DaemonMemoryInputV1[]=>{
 const next=random(777),rows:DaemonMemoryInputV1[]=[];
 for(let index=0;index<count;index++){
  const worktrees=Array.from({length:next(11)},(_,at)=>({id:`w${at}`,warmBytes:next(400)*MiB,inFlight:next(4)===0?1+next(3):0,lastUsedMilliseconds:next(2_000_000)})),reads=Array.from({length:next(5)},(_,at)=>({id:`r${at}`,declaredBytes:(1+next(900))*MiB}));
  rows.push({clients:next(80),worktrees,reads,nowMilliseconds:next(3_000_000)});
 }
 return rows;
};

test("policy and plans satisfy the closed schema under the repository validator and Ajv, and both reject the same mutations",()=>{
 const check=validator("Policy");
 expect(check(policy),JSON.stringify(check.errors?.[0])).toBe(true);expect(validateDaemonDocumentV1("Policy",policy)).toEqual([]);
 const input:DaemonMemoryInputV1={clients:3,worktrees:[{id:"w",warmBytes:100*MiB,inFlight:0,lastUsedMilliseconds:0}],reads:[{id:"r",declaredBytes:MiB}],nowMilliseconds:5};
 const plan=planDaemonMemoryV1(input),handover=planDaemonHandoverV1("b",[{snapshot:"a",inFlight:1,clients:0,idleMilliseconds:0}]);
 for(const[name,value]of[["MemoryInput",input],["MemoryPlan",plan],["HandoverPlan",handover]]as const){expect(validator(name)(value),name).toBe(true);expect(validateDaemonDocumentV1(name,value),name).toEqual([]);}
 const mutations:Array<[string,unknown,string,(value:any)=>void]>=[
  ["Policy",policy,"extra",value=>{value.extra=1;}],["Policy",policy,"oneLanguage",value=>{value.languages=["en"];}],["Policy",policy,"budget0",value=>{value.budget.totalBytes=0;}],["Policy",policy,"noDe",value=>{delete value.texts.summary.de;}],["Policy",policy,"tag",value=>{value.identity.tagLength=4;}],
  ["MemoryPlan",plan,"fitsText",value=>{value.fits="yes";}],["MemoryPlan",plan,"badReason",value=>{value.evict=[{worktree:"w",reason:"bored"}];}],["MemoryPlan",plan,"extra",value=>{value.x=1;}],
  ["HandoverPlan",handover,"badAction",value=>{value.rows[0].action="kill";}],["MemoryInput",input,"read0",value=>{value.reads[0].declaredBytes=0;}],
 ];
 for(const[name,base,label,mutate]of mutations){const copy=JSON.parse(JSON.stringify(base));mutate(copy);expect(validator(name)(copy),label).toBe(false);expect(validateDaemonDocumentV1(name as never,copy).length,label).toBeGreaterThan(0);}
});

test("every text exists in English and German with the same placeholders",()=>{
 const holes=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(row=>row[1]).sort();
 for(const[key,row]of Object.entries(policy.texts))expect(holes(row.en),key).toEqual(holes(row.de));
 expect(daemonLanguagesV1({SEMIO_LANGUAGE:"en"})).toEqual(["en"]);expect(daemonLanguagesV1({})).toEqual(["en","de"]);
});

test("the daemon identity is the snapshot, the user and the state root: equal to Python and to shasum, independent of any checkout, different per snapshot",()=>{
 const cases:[string,string,string][]=[["snap-a","501",""],["snap-a","502",""],["snap-b","501",""],["snap-a","501","/var/state"],["🧰️unicode","501","/ü"]];
 const expected=oracle({tags:cases}).tags;
 cases.forEach((row,index)=>{expect(daemonTagV1(...row),String(index)).toBe(expected[index]!);});
 expect(new Set(expected).size).toBe(cases.length);
 const external=spawnSync("shasum",["-a","256"],{input:`${policy.identity.salt}\u0000snap-a\u0000501\u0000`,encoding:"utf8"});
 if(external.status===0)expect(external.stdout.slice(0,12)).toBe(expected[0]);
 expect(createHash("sha256").update(`${policy.identity.salt}\u0000snap-a\u0000501\u0000`).digest("hex").slice(0,12)).toBe(expected[0]);
});

test("the endpoint stays within sockaddr_un, falls back to the short directory, refuses with both languages when nothing fits and is a pipe on Windows",()=>{
 const cases=[{snapshot:"snap-a",user:"501",tmpdir:"/tmp/x"},{snapshot:"snap-a",user:"501",xdg:"/run/user/501"},{snapshot:"snap-a",user:"501",tmpdir:"/var/folders/pm/zdg449hs6r33w_2gtsn23byc0000gn/T/"},{snapshot:"snap-a",user:"501",tmpdir:"/private/var/folders/pm/zdg449hs6r33w_2gtsn23byc0000gn/T/semio/very/long/runtime/directory"},{snapshot:"snap-a",user:"501",tmpdir:"/"+"x".repeat(120)}];
 const expected=oracle({endpoints:cases}).endpoints;
 cases.forEach((row,index)=>{
  const environment:Record<string,string>=row.xdg?{XDG_RUNTIME_DIR:row.xdg}:{TMPDIR:row.tmpdir!};
  if(expected[index]!.endpoint===null){expect(()=>daemonEndpointsV1(row.snapshot,{environment,platform:"darwin",user:row.user})).toThrow(/Socket-Pfad/u);return;}
  const mine=daemonEndpointsV1(row.snapshot,{environment,platform:"darwin",user:row.user});
  expect(mine.endpoint,String(index)).toBe(expected[index]!.endpoint!);expect(Buffer.byteLength(mine.endpoint)).toBeLessThanOrEqual(policy.identity.socketMaximumBytes);expect(mine.tag).toBe(expected[index]!.tag);
 });
 const pipe=daemonEndpointsV1("snap-a",{environment:{LOCALAPPDATA:"C:\\Users\\u\\AppData\\Local"},platform:"win32",user:"501"});expect(pipe.endpoint).toStartWith("\\\\.\\pipe\\semio-repo-daemon-501-");
 const here=daemonEndpointsV1("snap-a",{environment:{TMPDIR:"/tmp"},platform:"linux",user:"501"}),elsewhere=daemonEndpointsV1("snap-a",{environment:{TMPDIR:"/tmp"},platform:"linux",user:"501"});
 expect(here).toEqual(elsewhere);expect(daemonEndpointsV1("snap-b",{environment:{TMPDIR:"/tmp"},platform:"linux",user:"501"}).endpoint).not.toBe(here.endpoint);
});

test("the memory plan equals the independent Python model on 400 random moments, and never releases a worktree with a request in flight",()=>{
 const cases=inputs(400),expected=oracle({plans:cases}).plans;
 cases.forEach((input,index)=>{
  const plan=planDaemonMemoryV1(input);expect(plan,`case ${index}`).toEqual(expected[index] as never);expect(validateDaemonDocumentV1("MemoryPlan",plan)).toEqual([]);
  for(const row of plan.evict)expect(input.worktrees.find(item=>item.id===row.worktree)!.inFlight,`case ${index}`).toBe(0);
 });
 const kinds=new Set(cases.flatMap(input=>planDaemonMemoryV1(input).evict.map(row=>row.reason)));expect([...kinds].sort()).toEqual(["idle","pressure"]);
 const verdicts=new Set(cases.flatMap(input=>planDaemonMemoryV1(input).reads.map(row=>row.verdict)));expect([...verdicts].sort()).toEqual(["admit","defer","refuse"]);
});

test("one gibibyte holds for 1 to 64 clients: with nothing in flight the plan always fits by releasing the least recently used worktrees, and an oversize read waits or is refused instead of exceeding the budget",()=>{
 for(const clients of[1,2,4,8,16,32,64]){
  const worktrees=Array.from({length:8},(_,at)=>({id:`w${at}`,warmBytes:300*MiB,inFlight:0,lastUsedMilliseconds:1000+at}));
  const plan=planDaemonMemoryV1({clients,worktrees,reads:[{id:"small",declaredBytes:100*MiB},{id:"huge",declaredBytes:700*MiB},{id:"never",declaredBytes:5000*MiB}],nowMilliseconds:2000});
  expect(plan.fits,`${clients} clients`).toBe(true);expect(plan.usedBytes,`${clients} clients`).toBeLessThanOrEqual(policy.budget.totalBytes);
  expect(plan.reads.find(row=>row.id==="never")!.verdict).toBe("refuse");expect(plan.reads.find(row=>row.id==="huge")!.verdict).toBe(700*MiB>policy.budget.totalBytes-policy.budget.daemonBaseBytes-clients*policy.budget.thinClientBytes-policy.budget.worktreeFloorBytes?"refuse":"defer");
  const kept=worktrees.length-plan.evict.length;expect(plan.evict.map(row=>row.worktree)).toEqual(worktrees.slice(0,plan.evict.length).map(row=>row.id));expect(kept).toBeGreaterThanOrEqual(0);
 }
 const baseline=(clients:number)=>clients*(MEASURED_CLI_FRONT_MB+MEASURED_GRAPH_WORKER_MB_LOW)*MiB;
 expect(baseline(12)).toBeGreaterThan(4*1024*MiB);
 expect(planDaemonMemoryV1({clients:12,worktrees:[{id:"w",warmBytes:200*MiB,inFlight:1,lastUsedMilliseconds:0}],reads:[],nowMilliseconds:1}).usedBytes).toBeLessThan(policy.budget.totalBytes/2);
});
const MEASURED_CLI_FRONT_MB=60,MEASURED_GRAPH_WORKER_MB_LOW=314;

test("a worktree with a request in flight is never released, even when the budget is exceeded: the plan then reports that it does not fit",()=>{
 const plan=planDaemonMemoryV1({clients:64,worktrees:[{id:"busy",warmBytes:900*MiB,inFlight:1,lastUsedMilliseconds:0}],reads:[],nowMilliseconds:99_999_999});
 expect(plan.evict).toEqual([]);expect(plan.fits).toBe(false);
 const idle=planDaemonMemoryV1({clients:1,worktrees:[{id:"old",warmBytes:10*MiB,inFlight:0,lastUsedMilliseconds:0}],reads:[],nowMilliseconds:policy.budget.idleEvictMilliseconds});
 expect(idle.evict).toEqual([{worktree:"old",reason:"idle"}]);
});

test("the plan is rendered in English and German",()=>{
 const input:DaemonMemoryInputV1={clients:3,worktrees:[{id:"w1",warmBytes:300*MiB,inFlight:0,lastUsedMilliseconds:0}],reads:[{id:"r1",declaredBytes:200*MiB},{id:"r2",declaredBytes:200*MiB},{id:"r3",declaredBytes:9000*MiB}],nowMilliseconds:policy.budget.idleEvictMilliseconds};
 const plan=planDaemonMemoryV1(input);
 expect(renderDaemonPlanV1("en",plan,input)).toEqual(["3 clients, 0 warm worktrees, 332 MiB of 1024 MiB used.","The warm state of w1 is released (idle for longer than the limit).","The read r2 waits: 200 MiB do not fit beside the running reads yet.","The read r3 declares 9000 MiB but at most 828 MiB fit beside the daemon and its clients."]);
 expect(renderDaemonPlanV1("de",plan,input)[2]).toBe("Das Lesen r2 wartet: 200 MiB passen neben den laufenden Lesevorgängen noch nicht.");
});

test("every request belongs to an agent; a cancel frame cancels one request, a closed connection cancels all of its requests and nobody else's",()=>{
 const clients=createDaemonClientsV1({policy:daemonPolicyV1,now:()=>5});
 for(const bad of["","anonymous","Unknown","default","a b","x".repeat(65)])expect(()=>clients.open("c0",{agent:bad,pid:1,worktree:"/w"}),bad).toThrow(DaemonRefusedErrorV1);
 try{clients.open("c0",{agent:"",pid:1,worktree:"/w"});}catch(error){expect((error as DaemonRefusedErrorV1).text.de).toContain("keinen Agenten");expect((error as DaemonRefusedErrorV1).text.en).toContain("names no agent");expect((error as DaemonRefusedErrorV1).code).toBe("anonymous-agent");}
 clients.open("c1",{agent:"H12",pid:11,worktree:"/a"});clients.open("c2",{agent:"H12",pid:12,worktree:"/b"});clients.open("c3",{agent:"H99",pid:13,worktree:"/a"});
 const a=clients.begin("c1",1,"graph"),b=clients.begin("c1",2,"run"),c=clients.begin("c2",1,"graph"),d=clients.begin("c3",1,"show");
 expect(a.key).toBe("c1:1");expect(a.agent).toBe("H12");expect(a.worktree).toBe("/a");expect(a.startedAtMilliseconds).toBe(5);
 expect(clients.summary()).toEqual([{agent:"H12",clients:2,operations:3},{agent:"H99",clients:1,operations:1}]);
 expect(clients.cancel("c1",1)).toBe(true);expect(a.signal.aborted).toBe(true);expect(b.signal.aborted).toBe(false);expect(clients.cancel("c1",1)).toBe(false);expect(clients.cancel("nope",1)).toBe(false);
 expect(clients.close("c1")).toEqual(["c1:2"]);expect(b.signal.aborted).toBe(true);expect(b.signal.reason).toBe("connection-closed");expect(c.signal.aborted).toBe(false);expect(d.signal.aborted).toBe(false);expect(clients.clients).toBe(2);
 clients.finish("c3",1);expect(clients.summary()).toEqual([{agent:"H12",clients:1,operations:1},{agent:"H99",clients:1,operations:0}]);
 expect(clients.cancelAgent("H12")).toEqual(["c2:1"]);expect(c.signal.aborted).toBe(true);expect(c.signal.reason).toBe("operator");
 expect(clients.close("c9")).toEqual([]);
});

test("the client limit is enforced with both languages, and a reconnect of a known connection does not count twice",()=>{
 const small=createDaemonClientsV1({policy:{...daemonPolicyV1,budget:{...daemonPolicyV1.budget,maximumClients:2}}});
 small.open("a",{agent:"x",pid:1,worktree:"/"});small.open("b",{agent:"y",pid:2,worktree:"/"});small.open("b",{agent:"y",pid:2,worktree:"/"});
 try{small.open("c",{agent:"z",pid:3,worktree:"/"});throw Error("not refused");}catch(error){expect((error as DaemonRefusedErrorV1).code).toBe("too-many-clients");expect((error as DaemonRefusedErrorV1).text.de).toBe("Der Maschinen-Dienst bedient höchstens 2 Clients; 2 sind verbunden.");}
});

test("the hand-over equals the Python model: the daemon of the promoted snapshot stays, others with a client or a plan drain, others with neither stop, a new one starts when none runs it",()=>{
 const cases=[{wanted:"b",daemons:[{snapshot:"a",inFlight:2,clients:0,idleMilliseconds:0},{snapshot:"b",inFlight:0,clients:0,idleMilliseconds:5},{snapshot:"c",inFlight:0,clients:0,idleMilliseconds:9}]},{wanted:"d",daemons:[{snapshot:"a",inFlight:0,clients:0,idleMilliseconds:0}]},{wanted:"x",daemons:[]},{wanted:"a",daemons:[{snapshot:"a",inFlight:3,clients:0,idleMilliseconds:0}]},{wanted:"b",daemons:[{snapshot:"a",inFlight:0,clients:2,idleMilliseconds:0}]}];
 const expected=oracle({handovers:cases}).handovers;
 cases.forEach((row,index)=>{const plan=planDaemonHandoverV1(row.wanted,row.daemons);expect(plan,String(index)).toEqual(expected[index] as never);expect(validateDaemonDocumentV1("HandoverPlan",plan)).toEqual([]);});
 expect(planDaemonHandoverV1("b",cases[0]!.daemons)).toEqual({start:false,rows:[{snapshot:"a",action:"drain"},{snapshot:"b",action:"retain"},{snapshot:"c",action:"stop"}]});
});
