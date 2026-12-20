import{afterAll,expect,test}from"bun:test";
import{spawn,spawnSync}from"node:child_process";
import{mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join,resolve}from"node:path";
import{Database}from"bun:sqlite";
import{ResourceLeaseTimeoutErrorV1,acquireExistingSharedResourceLeaseV1,acquireResourceLease,leaseBusyFailureV1,resourceLeasePathV1,waitOutBusyLeaseV1}from"../../🟦️.ts";
import{leaseQueueHolderV1,leaseUnpublishedHolderV1}from"../🟦️.ts";
import corpus from"./🔣️.json"with{type:"json"};

/** 🕵️ Contract: the holder of a lease that publishes nothing to the lease registry is named from the queue ticket or the open lease database, and an existing-only shared reader waits out a holder that is only busy for a moment.
 * @see ../🧬️schema/🔣️.json */
const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"holders-"));
afterAll(()=>rmSync(root,{recursive:true,force:true}));
const leases=resolve(import.meta.dir,"../../🟦️.ts"),resource="native-fixed-image:/x/p";

test("the process behind a queue ticket equals an independent Python reading of the tickets",()=>{
 const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout) as unknown[];
 const ours=corpus.rows.map(row=>leaseQueueHolderV1(row.tickets as never,row.requested as never,row.own,pid=>row.alive.includes(pid),row.now)??null);
 expect(ours).toEqual(oracle);
 expect(ours).toEqual(corpus.rows.map(row=>row.expect));
});

async function holdInChild(directory:string,mode:"exclusive",queued:boolean,seconds:number){
 const script=join(root,`holder-${queued?"queued":"plain"}.ts`);
 writeFileSync(script,`const m=await import(${JSON.stringify(leases)});const base={directory:${JSON.stringify(directory)},resource:${JSON.stringify(resource)},mode:${JSON.stringify(mode)} as "exclusive",signal:new AbortController().signal};globalThis.held=${queued?"await m.acquireQueuedResourceLease({...base,owner:'holder'})":"await m.acquireResourceLease(base)"};console.log("held");await new Promise(r=>setTimeout(r,${seconds*1000}));console.log(globalThis.held.mode);`);
 const child=spawn(process.execPath,[script],{env:{...process.env,SEMIO_LEASE_ORDER:"off",SEMIO_LEASE_REGISTRY_DIRECTORY:join(root,"registry")},stdio:["ignore","pipe","inherit"]});
 await new Promise<void>((done,fail)=>{child.stdout.once("data",()=>done());child.once("exit",code=>fail(Error("holder exited "+code)));});
 return child;
}
const request=(directory:string,timeoutMs:number)=>({directory,resource,mode:"shared" as const,signal:new AbortController().signal,timeoutMs});

test("a queued holder that publishes nothing is named from its queue ticket",async()=>{
 const directory=join(root,"queued"),child=await holdInChild(directory,"exclusive",true,20);
 try{
  const error=await acquireResourceLease(request(directory,300)).catch(failure=>failure) as ResourceLeaseTimeoutErrorV1;
  expect(error).toBeInstanceOf(ResourceLeaseTimeoutErrorV1);
  expect(error.holder).toMatchObject({pid:child.pid,via:"queue"});
  expect(error.texts.en).toContain(`behind the queued claim of process ${child.pid}`);
  expect(error.texts.de).toContain(`hinter dem eingereihten Anspruch von Prozess ${child.pid}`);
  expect(error.texts.en).not.toContain("held by no process");
 }finally{child.kill();}
});

test.skipIf(spawnSync("lsof",["-v"]).error!==undefined)("a holder without any ticket is named from the open lease database",async()=>{
 const directory=join(root,"plain"),child=await holdInChild(directory,"exclusive",false,20);
 try{
  const database=resourceLeasePathV1(directory,resource),third=spawnSync("lsof",["-t","--",database],{encoding:"utf8"}).stdout.split("\n").filter(Boolean).map(Number);
  expect(third).toContain(child.pid!);
  const error=await acquireResourceLease(request(directory,300)).catch(failure=>failure) as ResourceLeaseTimeoutErrorV1;
  expect(error.holder).toMatchObject({pid:child.pid,via:"open-file"});
  expect(leaseUnpublishedHolderV1(database,"shared")?.pid).toBe(child.pid);
  expect(error.texts.en).toContain(`held by process ${child.pid}`);
  expect(error.texts.en).toContain("publishes nothing to the lease registry");
 }finally{child.kill();}
});

test("a wait that is over names its holder at the moment it ran out, not when somebody reads the text",async()=>{
 const directory=join(root,"eager"),child=await holdInChild(directory,"exclusive",true,20);
 const error=await acquireResourceLease(request(directory,300)).catch(failure=>failure) as ResourceLeaseTimeoutErrorV1;
 child.kill();await new Promise(done=>child.once("exit",done));
 expect(error.texts.en).toContain(`process ${child.pid}`);
});

const busy=()=>Object.assign(new Error("database is locked"),{code:"SQLITE_BUSY",errcode:5});
const rule={patienceMilliseconds:3000,initialMilliseconds:20,maximumMilliseconds:250};

test("a real second connection that meets an exclusive holder fails with the failure the reader waits out",()=>{
 const file=join(root,"busy.sqlite"),holder=new Database(file),other=new Database(file);
 try{
  holder.exec("PRAGMA journal_mode=delete;CREATE TABLE t(a)");holder.exec("BEGIN EXCLUSIVE");
  other.exec("PRAGMA busy_timeout=0");
  let failure:unknown;try{other.exec("BEGIN");other.query("SELECT count(*) FROM t").get();}catch(error){failure=error;}
  expect(failure).toBeDefined();expect(leaseBusyFailureV1(failure)).toBe(true);
  expect(leaseBusyFailureV1(new Error("Existing lease database required"))).toBe(false);
  holder.exec("ROLLBACK");
 }finally{other.close();holder.close();}
});

test("a reader of an existing lease waits out a holder that is only busy for a moment, pausing at the declared pace",async()=>{
 let clock=0,tries=0;const pauses:number[]=[];
 const value=await waitOutBusyLeaseV1(async()=>{if(++tries<=5)throw busy();return "held";},rule,new AbortController().signal,cause=>cause as Error,()=>clock,async milliseconds=>{pauses.push(milliseconds);clock+=milliseconds;});
 expect(value).toBe("held");expect(tries).toBe(6);expect(pauses).toEqual([20,40,80,160,250]);
});

test("a holder that outlasts the patience ends the wait with the refusal given for it, after exactly the patience",async()=>{
 let clock=0,tries=0;const pauses:number[]=[];
 const error=await waitOutBusyLeaseV1(async()=>{tries++;throw busy();},rule,new AbortController().signal,cause=>Object.assign(new Error("gave up"),{cause}),()=>clock,async milliseconds=>{pauses.push(milliseconds);clock+=milliseconds;}).catch(failure=>failure) as Error&{cause:unknown};
 expect(error.message).toBe("gave up");expect(leaseBusyFailureV1(error.cause)).toBe(true);
 expect(pauses.reduce((sum,value)=>sum+value,0)).toBe(rule.patienceMilliseconds);expect(tries).toBe(pauses.length+1);
 const strict=await waitOutBusyLeaseV1(async()=>{throw busy();},{...rule,patienceMilliseconds:0},new AbortController().signal,cause=>Object.assign(new Error("strict"),{cause}),()=>0,async()=>{throw Error("never pauses");}).catch(failure=>failure) as Error;
 expect(strict.message).toBe("strict");
});

test("every other failure and a cancellation end the wait at once",async()=>{
 let tries=0;
 await expect(waitOutBusyLeaseV1(async()=>{tries++;throw new Error("Existing lease database required");},rule,new AbortController().signal,cause=>cause as Error)).rejects.toThrow("Existing lease database required");
 expect(tries).toBe(1);
 const stop=new AbortController();let pauses=0;
 await expect(waitOutBusyLeaseV1(async()=>{throw busy();},rule,stop.signal,cause=>cause as Error,Date.now,async()=>{pauses++;stop.abort(new Error("stopped"));})).rejects.toThrow("stopped");
 expect(pauses).toBe(1);
});

async function withControl<T>(name:string,body:(control:Parameters<typeof acquireExistingSharedResourceLeaseV1>[0]["control"])=>Promise<T>):Promise<T>{
 const issuer=await import("../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts");
 return issuer.withScriptProcessEnvelope(issuer.createScriptProcessEnvelope({version:1,owner:"test:"+name,maximumElapsedMilliseconds:60000},{},Date.now()),async original=>body(issuer.createIssuedResourceControlV1(original,name,30000)));
}

test("an existing-only shared reader waits out a holder that is only busy for a moment",()=>withControl("holders:existing",async control=>{
 const directory=join(root,"existing");
 (await acquireResourceLease({directory,resource,mode:"shared",signal:control.signal,control})).release();
 const writer=await acquireResourceLease({directory,resource,mode:"exclusive",signal:control.signal,control}),began=Date.now();
 setTimeout(()=>writer.release(),400);
 const reader=await acquireExistingSharedResourceLeaseV1({directory,resource,signal:control.signal,control});
 reader.release();
 expect(Date.now()-began).toBeGreaterThanOrEqual(350);
}));

test("an existing-only shared reader refuses with the typed, attributed timeout once the holder outlasts the patience",()=>withControl("holders:outlast",async control=>{
 const directory=join(root,"outlast"),policy=join(root,"policy.json");
 const authored=(await import("../../🧭️order/🔣️policy.json",{with:{type:"json"}})).default;
 writeFileSync(policy,JSON.stringify({...authored,gate:{...authored.gate,existingSharedPatienceMilliseconds:300}}));
 process.env.SEMIO_LEASE_ORDER_POLICY=policy;
 try{
  (await acquireResourceLease({directory,resource,mode:"shared",signal:control.signal,control})).release();
  const child=await holdInChild(directory,"exclusive",true,20);
  try{
   const began=Date.now(),error=await acquireExistingSharedResourceLeaseV1({directory,resource,signal:control.signal,control}).catch(failure=>failure) as ResourceLeaseTimeoutErrorV1;
   expect(error).toBeInstanceOf(ResourceLeaseTimeoutErrorV1);
   expect(Date.now()-began).toBeGreaterThanOrEqual(250);
   expect(error.holder).toMatchObject({pid:child.pid});
   expect(error.texts.en).toContain(String(child.pid));
  }finally{child.kill();}
 }finally{delete process.env.SEMIO_LEASE_ORDER_POLICY;}
}));
