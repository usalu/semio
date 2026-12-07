import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {agentSessionAddressV1,agentSessionCapacityRowsV1,agentSessionStoreV1,deriveAgentSessionV1,listAgentSessionsV1,openAgentSessionV1,renderAgentSessionCapacityV1,type AgentSessionV1} from "../../🟦️.ts";
import {buildLeaseReportV1,formatLeaseReportV1,readLeaseReportV1,runLeasesCommandV1} from "../../../🔒️leases/📋️status/🟦️.ts";
import {evaluateHostCapacityV1,orderHostWaitersV1,type HostGrantV1,type HostRequestV1,type HostWaiterV1} from "../../../🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import fixture from "../../../🔒️leases/🧭️order/🧪️tests/🧫️fixtures/🔣️.json";
import vectors from "../🧫️fixtures/🔣️.json";
import {findAgentSessionWorktreeV1} from "../../🟦️.ts";

const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"ad-"));
afterAll(()=>rmSync(root,{recursive:true,force:true}));
const worker=resolve(import.meta.dir,"../📥️worker/🟦️.ts");
let counter=0;
const fresh=()=>{const base=join(root,String(++counter));mkdirSync(join(base,"sessions"),{recursive:true});mkdirSync(join(base,"leases"),{recursive:true});mkdirSync(join(base,"registry"),{recursive:true});writeFileSync(join(base,"policy.json"),JSON.stringify(fixture.policy));return {base,sessions:join(base,"sessions"),leases:join(base,"leases"),registry:join(base,"registry"),policy:join(base,"policy.json")};};
const environment=(setup:ReturnType<typeof fresh>,extra:Record<string,string>={})=>({...process.env,SEMIO_AGENT_SESSION_DIRECTORY:setup.sessions,SEMIO_LEASE_REGISTRY_DIRECTORY:setup.registry,SEMIO_LEASE_ORDER_POLICY:setup.policy,SEMIO_LANGUAGE:"en",...extra} as Record<string,string>);
const spawn=(setup:ReturnType<typeof fresh>,spec:Record<string,unknown>,extra:Record<string,string>={})=>{
 const child=Bun.spawn([process.execPath,worker,JSON.stringify({worktree:"/work/tree",...spec})],{stdin:"pipe",stdout:"pipe",stderr:"pipe",env:environment(setup,extra)});
 const lines:string[]=[];let buffer="";const waiting:{prefix:string;resolve:(line:string)=>void}[]=[];
 (async()=>{const decoder=new TextDecoder();for await(const chunk of child.stdout as unknown as AsyncIterable<Uint8Array>){buffer+=decoder.decode(chunk);for(let at=buffer.indexOf("\n");at>=0;at=buffer.indexOf("\n")){const text=buffer.slice(0,at);buffer=buffer.slice(at+1);lines.push(text);for(const entry of [...waiting])if(text.startsWith(entry.prefix)){waiting.splice(waiting.indexOf(entry),1);entry.resolve(text);}}}})();
 const errors:string[]=[];(async()=>{for await(const chunk of child.stderr as unknown as AsyncIterable<Uint8Array>)errors.push(new TextDecoder().decode(chunk));})();
 return {pid:child.pid,send:(text:string)=>{child.stdin.write(text+"\n");child.stdin.flush();},done:child.exited,errors,stop:()=>{try{child.kill();}catch{}},
  next:(prefix:string,milliseconds=20000)=>{const found=lines.find(line=>line.startsWith(prefix));if(found)return Promise.resolve(found);return new Promise<string>((resolveLine,reject)=>{waiting.push({prefix,resolve:resolveLine});setTimeout(()=>reject(Error(`child ${child.pid} never printed ${prefix}: ${lines.join("|")} ${errors.join("")}`)),milliseconds);});}};
};

test("six processes opening the same identity at once create one record and agree on the session; a second identity gets its own",async()=>{
 const setup=fresh(),clients=Array.from({length:6},()=>spawn(setup,{mode:"open",agent:"shared-agent"})),other=spawn(setup,{mode:"open",agent:"other-agent"});
 const answers=await Promise.all(clients.map(async client=>JSON.parse((await client.next("SESSION ")).slice(8)))),second=JSON.parse((await other.next("SESSION ")).slice(8));
 await Promise.all([...clients,other].map(client=>client.done));
 expect(new Set(answers.map(row=>row.id)).size).toBe(1);expect(new Set(answers.map(row=>row.address)).size).toBe(1);expect(second.id).not.toBe(answers[0].id);
 const store=agentSessionStoreV1(setup.sessions,answers[0].address.slice(0,12));expect(listAgentSessionsV1(store).map(row=>row.session.agent.id).sort()).toEqual(["other-agent","shared-agent"]);
 const ledger=readFileSync(join(store.directory,"ledger.jsonl"),"utf8").trim().split("\n").map(row=>JSON.parse(row));expect(ledger.filter(row=>row.event==="open").length).toBe(2);
 expect(readdirSync(store.directory).filter(name=>name.endsWith(".lock")||name.endsWith(".tmp"))).toEqual([]);
});

test("adopting a session puts its address into the environment and a child resolves the same session without walking the process tree",async()=>{
 const setup=fresh(),child=spawn(setup,{mode:"adopt",ancestry:[{pid:4242,started:"s",command:"/usr/local/bin/claude --resume"}]},{CLAUDE_CODE_SESSION_ID:"",CODEX_THREAD_ID:""});
 const adopted=JSON.parse((await child.next("ADOPTED ")).slice(8)),inner=JSON.parse((await child.next("CHILD ")).slice(6));
 expect(inner.id).toBe(adopted.id);expect(adopted.address).toMatch(/^[0-9a-f]{12}\.a[a-z0-9]+$/u);
 const rows=listAgentSessionsV1(agentSessionStoreV1(setup.sessions,adopted.address.slice(0,12)));expect(rows[0]!.session.anchors).toEqual([{pid:4242,started:"s"}]);expect(rows[0]!.session.agent.origin).toBe("process");
});

test("a session whose owner process is gone is collected after the collection window, and one whose owner lives is kept for a day",async()=>{
 const setup=fresh(),holder=spawn(setup,{mode:"hold"}),pid=Number((await holder.next("READY ")).slice(6));
 const store=agentSessionStoreV1(setup.sessions,"3c20d9163894"),open=(agent:string,ownerPid:number)=>openAgentSessionV1(store,deriveAgentSessionV1({agent,environment:{},ancestry:[],ownerPid}),{now:0}).session;
 const alive=open("alive-owner",pid),dead=open("dead-owner",(()=>{const gone=Bun.spawnSync([process.execPath,"-e","0"]);return gone.pid;})());
 const rows=listAgentSessionsV1(store,{now:10_000_000}),by=Object.fromEntries(rows.map(row=>[row.session.agent.id,row.state]));
 expect(by["alive-owner"]).toBe("idle");expect(by["dead-owner"]).toBe("gone");
 const late=listAgentSessionsV1(store,{now:200_000_000}),laterBy=Object.fromEntries(late.map(row=>[row.session.agent.id,row.state]));
 expect(laterBy["alive-owner"]).toBe("gone");expect(laterBy["dead-owner"]).toBe("gone");
 holder.send("go");await holder.done;
 expect(alive.id).not.toBe(dead.id);
});

test("leases carry the session of their process into the registry and the lease report names session and agent in both languages",async()=>{
 const setup=fresh(),session=openAgentSessionV1(agentSessionStoreV1(setup.sessions,"3c20d9163894"),deriveAgentSessionV1({agent:"lease-agent",environment:{},ancestry:[]})).session,address=agentSessionAddressV1(session);
 const holder=spawn(setup,{mode:"lease",directory:setup.leases,resource:"outer:probe"},{SEMIO_AGENT_SESSION:address});
 await holder.next("HELD");
 const entries=readdirSync(join(setup.registry)).flatMap(folder=>{try{return readdirSync(join(setup.registry,folder)).filter(name=>/^\d+-\d+\.json$/u.test(name)).map(name=>JSON.parse(readFileSync(join(setup.registry,folder,name),"utf8")));}catch{return [];}});
 expect(entries.length).toBe(1);expect(entries[0].session).toBe(address);
 const env=environment(setup),report=readLeaseReportV1(setup.leases,env,Date.now(),0);
 expect(report.holders.length).toBe(1);expect(report.holders[0]).toMatchObject({session:address,agent:"lease-agent",resource:"outer:probe"});
 expect(formatLeaseReportV1("en",report).join("\n")).toContain(`session ${session.id} (lease-agent)`);expect(formatLeaseReportV1("de",report).join("\n")).toContain(`Sitzung ${session.id} (lease-agent)`);
 const lines:string[]=[];await runLeasesCommandV1(["status","--json"],{environment:env,write:line=>lines.push(line),directory:setup.leases});expect(JSON.parse(lines.join("\n")).holders[0]).toMatchObject({session:address,agent:"lease-agent"});
 holder.send("release");await holder.next("DONE");await holder.done;
 const without=buildLeaseReportV1({directory:setup.leases,atMs:Date.now(),entries:[{version:1,pid:process.pid,startedAtMs:1,updatedAtMs:Date.now(),command:"x",directory:setup.leases,standing:{version:1,priority:"agent",implementation:{digest:"0123456789abcdef",loadedAtMs:1,components:{}},progressAtMs:1},holds:[{resource:"outer:probe",mode:"shared",sinceMs:1,task:1}],waits:[]}],queues:[],violations:[]},env);
 expect(without.holders[0]!.session).toBeUndefined();expect(formatLeaseReportV1("en",without).join("\n")).not.toContain("session ");
});

const request=(id:string,megabytes:number):HostRequestV1=>({id,operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1});
const waiter=(id:string,session:string|undefined,weight:number|undefined,arrived:number):HostWaiterV1=>({request:request(id,100),arrivedAtMs:arrived,pid:1,startMs:1,...session===undefined?{}:{session,weight:weight!}});
const grant=(session:string,reserved:number):HostGrantV1=>({id:"g"+session+reserved,operation:"run",jobs:1,cpu:1,reservedMegabytes:reserved,admittedAtMs:0,observedMegabytes:null,pid:1,startMs:1,bootAtMs:0,session});

test("the admission queue serves the session holding the least memory per unit of weight first, then by arrival, and ignores sessions when none is named",()=>{
 const a="0123456789ab.sa",b="0123456789ab.sb",c="0123456789ab.sc";
 const queue=[waiter("w1",a,1,1),waiter("w2",b,1,2),waiter("w3",c,2,3),waiter("w4",undefined,undefined,4)];
 expect(orderHostWaitersV1(queue).map(row=>row.request.id)).toEqual(["w1","w2","w3","w4"]);
 expect(orderHostWaitersV1(queue,[grant(a,800),grant(b,300)]).map(row=>row.request.id)).toEqual(["w3","w4","w2","w1"]);
 expect(orderHostWaitersV1(queue,[grant(a,800),grant(b,300),grant(c,700)]).map(row=>row.request.id)).toEqual(["w4","w2","w3","w1"]);
 const heavy="0123456789ab.sx",light="0123456789ab.sy";
 expect(orderHostWaitersV1([waiter("wy",light,1,1),waiter("wx",heavy,3,2)],[grant(heavy,300),grant(light,200)]).map(row=>row.request.id),"300 MB at weight 3 is less than 200 MB at weight 1").toEqual(["wx","wy"]);
 expect(orderHostWaitersV1([waiter("wy",light,1,1),waiter("wx",heavy,1,2)],[grant(heavy,300),grant(light,200)]).map(row=>row.request.id)).toEqual(["wy","wx"]);
 const interactive=[{...waiter("i1",a,1,9),request:{...request("i1",100),priority:"interactive" as const}},...queue];
 expect(orderHostWaitersV1(interactive,[grant(a,800)])[0]!.request.id).toBe("i1");
 let seed=11;const next=()=>(seed=(seed*1103515245+12345)&0x7fffffff);
 for(let round=0;round<200;round++){
  const sessions=["s0","s1","s2","s3"].map(name=>"0123456789ab."+name),weights=sessions.map(()=>1+next()%4),held=sessions.map(()=>next()%1000);
  const rows=Array.from({length:6},(_,index)=>{const at=next()%4;return waiter("w"+index,sessions[at],weights[at],index);}),ledger=sessions.map((name,index)=>grant(name,held[index]!));
  const order=orderHostWaitersV1(rows,ledger),load=(row:HostWaiterV1)=>held[sessions.indexOf(row.session!)]!/weights[sessions.indexOf(row.session!)]!;
  for(let index=1;index<order.length;index++)expect(load(order[index-1]!)).toBeLessThanOrEqual(load(order[index]!)+1e-9);
 }
});

test("a session that already holds memory does not delay another session's equally sized request in the full decision",()=>{
 const policy={memory:{floorBasisPoints:0,floorMinimumMegabytes:0,floorMaximumMegabytes:0,budgetBasisPoints:10000,rampMilliseconds:0},load:{perCoreCeiling:99,overrideAfterMilliseconds:99999},swap:{ceilingBasisPoints:10000,activeBasisPointsPerSecond:10,outBasisPointsPerSecond:99999,shortBasisPoints:10000},files:{ceilingBasisPoints:10000},attaches:{maximum:99},wait:{bypassMilliseconds:60000,maximumBypasses:99,agingMilliseconds:9999999,lendAfterMilliseconds:30000}} as never;
 const host={atMs:0,totalMegabytes:1000,availableMegabytes:1000,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,cores:8,pressure:"normal",openFiles:null,openFilesMaximum:null,attachedImages:null} as never;
 const heavy="0123456789ab.sheavy",light="0123456789ab.slight",busy=[{...grant(heavy,700),observedMegabytes:700}];
 const queue=[waiter("first",heavy,1,1),waiter("second",light,1,2)].map(row=>({...row,request:request(row.request.id,250)}));
 const decided=evaluateHostCapacityV1(policy,host,busy,queue,10);
 expect(decided.decisions.map(row=>[row.id,row.verdict])).toEqual([["second","admit"],["first","wait"]]);
 const without=evaluateHostCapacityV1(policy,host,busy.map(row=>({...row,session:undefined})),queue.map(row=>({...row,session:undefined})),10);
 expect(without.decisions.map(row=>row.id)).toEqual(["first","second"]);
});

test("capacity rows group grants and waiters by session, add agent, weight and live share, and render in both languages",()=>{
 const setup=fresh(),store=agentSessionStoreV1(setup.sessions,"3c20d9163894"),open=(agent:string,weight:number)=>openAgentSessionV1(store,deriveAgentSessionV1({agent,environment:{},ancestry:[]}),{weight}).session;
 const one=open("one",1),three=open("three",3),a=agentSessionAddressV1(one),b=agentSessionAddressV1(three),ghost="3c20d9163894.aghost";
 const rows=agentSessionCapacityRowsV1({grants:[{session:a,reservedMegabytes:100},{session:a,reservedMegabytes:50},{session:ghost,reservedMegabytes:7},{reservedMegabytes:9}],waiters:[{session:b,weight:3},{session:a,weight:1}]},setup.sessions);
 expect(rows.map(row=>[row.address,row.agent,row.grants,row.reservedMegabytes,row.waiters,row.weight,row.shareBasisPoints])).toEqual([[a,"one",2,150,1,1,2000],[b,"three",0,0,1,3,6000],[ghost,ghost,1,7,0,1,2000]].sort((x,y)=>String(x[0])<String(y[0])?-1:1));
 expect(renderAgentSessionCapacityV1(rows,"en")[0]).toBe("Agent sessions with capacity: 3.");expect(renderAgentSessionCapacityV1(rows,"de")[1]).toContain("Zusage(n)");expect(renderAgentSessionCapacityV1([],"en")).toEqual([]);
});

test("the budget is divided between agents: one agent in two worktrees never shows a 0 % row behind waiters, and the shares equal the independent python oracle",()=>{
 const python=Bun.which("python3")??"python3",done=Bun.spawnSync([python,"-I",resolve(import.meta.dir,"../🐍️.py"),resolve(import.meta.dir,"../🧫️fixtures/🔣️.json")]),oracle=JSON.parse(new TextDecoder().decode(done.stdout)).gateShares as Record<string,number>[];
 expect(oracle.length).toBe(vectors.gateShares.length);
 for(const [index,row] of vectors.gateShares.entries()){
  const setup=fresh(),open=(worktree:string,agent:string,weight:number)=>openAgentSessionV1(agentSessionStoreV1(setup.sessions,worktree),deriveAgentSessionV1({agent,environment:{},ancestry:[]}),{weight}).session;
  for(const live of row.live)open("0123456789ab",live.agent,live.weight);
  const addresses=row.rows.map(each=>agentSessionAddressV1(open(each.address.slice(0,12),each.agent,each.weight)));
  const rows=agentSessionCapacityRowsV1({grants:[],waiters:addresses.map((session,at)=>({session,weight:row.rows[at]!.weight}))},setup.sessions),byAddress=new Map(rows.map(each=>[each.address,each.shareBasisPoints]));
  const got=Object.fromEntries(row.rows.map((each,at)=>[each.address,byAddress.get(addresses[at]!)]));
  expect(got,row.name).toEqual(row.shares as Record<string,number|undefined>);expect(got,row.name).toEqual(oracle[index]!);
  for(const each of rows)expect(each.waiters>0?each.shareBasisPoints:1,row.name).toBeGreaterThan(0);
 }
});

test("a workspace nested in the repository with its own marker belongs to the worktree around it, a stray marker above a repository does not swallow it",()=>{
 const tree=(...present:string[])=>(path:string)=>present.map(row=>resolve(row)).includes(resolve(path));
 const nested=tree("/h/.🧬semio","/h/r/.🧬semio","/h/r/.git","/h/r/✏️s/.🧬semio","/h/r/sub/.git");
 expect(findAgentSessionWorktreeV1("/h/r/✏️s/deep",nested)).toBe(resolve("/h/r"));
 expect(findAgentSessionWorktreeV1("/h/r/sub",nested)).toBe(resolve("/h/r"));
 expect(findAgentSessionWorktreeV1("/h/r",nested)).toBe(resolve("/h/r"));
 expect(findAgentSessionWorktreeV1("/l/x",tree("/l/.git"))).toBe(resolve("/l"));
 expect(findAgentSessionWorktreeV1("/m/y",tree("/m/.🧬semio","/.🧬semio"))).toBe(resolve("/m"));
 expect(findAgentSessionWorktreeV1("/none",tree())).toBeUndefined();
});
