from pathlib import Path
import sys

w=Path('🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden')
p=w/'🔁️loop/🟦️.ts';s=p.read_text();original=s

def change(a,b):
 global s
 n=s.count(a)
 if n!=1: raise RuntimeError(f'loop anchor count {n}: {a[:100]}')
 s=s.replace(a,b)

change('import {execFile,spawn,spawnSync} from "node:child_process";', 'import {execFile,spawn,spawnSync} from "node:child_process";\nimport {createWardenOfferV1,type WardenOwnerV1} from "../🤝️handover/🟦️.ts";\nimport {wardenSourceDigestV1} from "../🧬️source/🟦️.ts";')
change('import {currentHostProbeV1,observeTreeMegabytesV1,readHostSampleV1,readHostTextV1,readLinuxChargesV1,type HostSampleRecordV1,type HostTextReaderV1} from "../../📡️sampling/🟦️.ts";', 'import {currentHostProbeV1,observeTreeMegabytesV1,readHostTextV1,readLinuxChargesV1,type HostTextReaderV1} from "../../📡️sampling/🟦️.ts";\nimport {readWardenHostSampleV1} from "../📡️sample/🟦️.ts";')
change('chargedHostMegabytesV1,isHostCapacityV1,type HostCapacityPolicyV1', 'chargedHostMegabytesV1,hostFloorMegabytesV1,isHostCapacityV1,type HostCapacityPolicyV1')
change('HOST_WARDEN_ENTRY_V1,HOST_WARDEN_SOURCES_V1,HOST_WARDEN_POLICY_V1', 'HOST_WARDEN_ENTRY_V1,HOST_WARDEN_POLICY_V1')
change('sample:()=>Promise<HostWardenHostV1>;table:', 'sample:()=>Promise<HostWardenHostV1>;sampleEvidence?:()=>Readonly<{atMs:number;availableObserved:boolean}>|undefined;table:')
change('options?:Readonly<{memoryHold?:boolean}>):void;busy()', 'options?:Readonly<{memoryHold?:boolean;memoryDanger?:boolean}>):void;busy()')
change('handover?:number;ready?:(code:string)=>void;successor?:(code:string,signal:AbortSignal)=>Promise<Readonly<{alive:()=>boolean}>|undefined>;watermark?', 'handover?:number;handoverStart?:string;handoverCode?:string;successor?:(owner:WardenOwnerV1,code:string,deadline:number)=>ReturnType<typeof createWardenOfferV1>|undefined;watermark?')
change('export function hostWardenCodeDigestV1():string{\n const hash=createHash("sha256");\n for(const path of HOST_WARDEN_SOURCES_V1)hash.update(readFileSync(fileURLToPath(new URL(path,import.meta.url))));\n return hash.digest("hex").slice(0,16);\n}', 'export function hostWardenCodeDigestV1():string{\n return wardenSourceDigestV1(fileURLToPath(new URL("../🧬️schema/🔣️.json",import.meta.url)),fileURLToPath(new URL(".",import.meta.url)),OWN_WORKSPACE);\n}')
change(' const platform=options.platform??process.platform,directory=hostWardenDirectoryV1(options.directory);\n const swapHistory:', ' const platform=options.platform??process.platform,directory=hostWardenDirectoryV1(options.directory);\n let sampleEvidence:Readonly<{atMs:number;availableObserved:boolean}>|undefined;\n const swapHistory:')
change('  sample:async()=>{\n   const record:HostSampleRecordV1=await readHostSampleV1(options.hostPolicy,quick,previous),interval=previous===undefined?0:Math.round(record.host.atMs-previous.atMs);', '  sampleEvidence:()=>sampleEvidence,\n  sample:async()=>{\n   sampleEvidence=undefined;\n   const sampled=await readWardenHostSampleV1(options.hostPolicy,quick,previous,Date.now,process.env,{skipsAttachedImages:true}),record=sampled.record,interval=previous===undefined?0:Math.round(record.host.atMs-previous.atMs);\n   sampleEvidence=sampled.evidence;')
marker='/** 🔁️ Runs the host warden until it has no subject for `idleMilliseconds`'
pos=s.index(marker)
s=s[:pos]+'''/** 🛡️ Refuses collectors without fresh observed host memory above their admitted floor. */
export function wardenCollectorMemoryDangerV1(host:HostWardenHostV1|undefined,evidence:Readonly<{atMs:number;availableObserved:boolean}>|undefined,now:number,policy:HostCapacityPolicyV1|undefined):boolean{
 const need=policy?.operations.find(operation=>operation.name==="command")?.fixedMegabytes;
 if(host===undefined||evidence?.availableObserved!==true||policy===undefined||need===undefined||!Number.isFinite(need)||need<=0||!Number.isFinite(host.totalMegabytes)||host.totalMegabytes<=0||!Number.isFinite(host.availableMegabytes)||host.availableMegabytes<0||host.availableMegabytes>host.totalMegabytes||!(host.pressure==="normal"||host.pressure==="warn"||host.pressure==="critical")||!Number.isFinite(evidence.atMs)||evidence.atMs>now||now-evidence.atMs>policy.wait.sampleMaximumAgeMilliseconds)return true;
 return host.pressure==="critical"||host.availableMegabytes<hostFloorMegabytesV1(policy,host)+need;
}

'''+s[pos:]
change(' const tryLock=():number|undefined=>{\n  for(let attempt=0;attempt<3;attempt++){', ' const tryLock=():number|undefined=>{\n  if(options.signal?.aborted)return 0;\n  if(options.handover!==undefined&&(!options.handoverStart||!options.handoverCode||hostWardenCodeDigestV1()!==options.handoverCode))return 0;\n  for(let attempt=0;attempt<3;attempt++){')
change('   if(isHostWardenV1("Lock",held)){const lock=held as {pid:number;start:string};if(alive(lock.pid)&&(lock.start===""||wardenProcessStartV1(lock.pid,platform)===lock.start))return lock.pid;}\n   rmSync(lockFile,{force:true});', '   if(isHostWardenV1("Lock",held)){const lock=held as {pid:number;start:string};if(options.handover!==undefined&&(lock.pid!==options.handover||lock.start!==options.handoverStart))return lock.pid;if(alive(lock.pid)&&(options.handover!==undefined||lock.start===""||wardenProcessStartV1(lock.pid,platform)===lock.start))return lock.pid;}\n   else if(options.handover!==undefined)return 0;\n   rmSync(lockFile,{force:true});')
change(' if(options.handover!==undefined&&locked===options.handover)try{options.ready?.(code);}catch{}\n','')
change(' let candidate:Readonly<{code:string;controller:AbortController;state:{result?:Readonly<{alive:()=>boolean}>;done:boolean}}> | undefined,handoverCleanup=false;', ' let candidate:ReturnType<typeof createWardenOfferV1>|undefined,handoverCleanup=false;')
change('   if(options.watermark!==undefined){try{options.watermark.tick(mode(),{memoryHold});if(options.watermark.busy())lastSubjectAt=ports.now();}catch(error){ports.write(`[warden] disk watermark failed / Platten-Wasserstand fehlgeschlagen: ${String((error as Error)?.message??error).split("\\n")[0]}`);}}\n','')
change('    const[sampled,rows]=await Promise.all([ports.sample(),ports.table()]),now=ports.now();', '    const[sampled,rows]=await Promise.all([ports.sample(),ports.table()]),now=ports.now();\n    if(options.watermark!==undefined){try{options.watermark.tick(mode(),{memoryHold,memoryDanger:wardenCollectorMemoryDangerV1(sampled,ports.sampleEvidence?.(),now,options.hostPolicy)});if(options.watermark.busy())lastSubjectAt=ports.now();}catch(error){ports.write(`[warden] disk watermark failed / Platten-Wasserstand fehlgeschlagen: ${String((error as Error)?.message??error).split("\\n")[0]}`);}}')
change('if(now-lastSubjectAt>=policy.idleMilliseconds){stopReason="idle";break;}', 'if(now-lastSubjectAt>=policy.idleMilliseconds&&candidate===undefined){stopReason="idle";break;}')
change('   }catch(error){ports.write(`[warden] tick failed / Tick fehlgeschlagen: ${String((error as Error)?.message??error).split("\\n")[0]}`);counters.ticks++;}', '   }catch(error){try{options.watermark?.tick(mode(),{memoryHold,memoryDanger:true});if(options.watermark?.busy())lastSubjectAt=ports.now();}catch{}ports.write(`[warden] tick failed / Tick fehlgeschlagen: ${String((error as Error)?.message??error).split("\\n")[0]}`);counters.ticks++;}')
change('    if(current!==code&&candidate===undefined&&options.successor){\n     const controller=new AbortController(),state:{result?:Readonly<{alive:()=>boolean}>;done:boolean}={done:false};candidate={code:current,controller,state};\n     try{void options.successor(current,controller.signal).then(result=>{state.result=result;state.done=true;},()=>{state.done=true;});}catch{state.done=true;}\n    }', '    if(current!==code&&candidate===undefined&&selfStart!==""&&isHostWardenV1("Lock",readJson(lockFile))){try{candidate=options.successor?.({pid:process.pid,start:selfStart},current,ports.now()+policy.handoverWaitMilliseconds);}catch{}}')
a=s.index('   if(candidate?.state.done){');b=s.index('   const tight=level!=="calm"',a)
s=s[:a]+'''   if(candidate!==undefined){
    let current="";try{current=options.sources===undefined?hostWardenCodeDigestV1():await options.sources();}catch{}
    let held=readJson(lockFile),valid=isHostWardenV1("Lock",held)&&wardenProcessStartV1(process.pid,platform)===selfStart&&candidate.valid(held,current,ports.now());
    if(valid&&candidate.eligible(held,current,ports.now())&&candidate.state()==="waiting"){
     try{await options.watermark?.stop({detach:true});}catch{}
     if(suspended.size>0){const rows=await ports.table().catch(()=>[] as readonly HostWardenRowV1[]);resumeAll(rows);if(last!==undefined)writeState(last.host,last.decision,last.subjects);}
     current="";try{current=options.sources===undefined?hostWardenCodeDigestV1():await options.sources();}catch{}
     held=readJson(lockFile);valid=isHostWardenV1("Lock",held)&&wardenProcessStartV1(process.pid,platform)===selfStart&&candidate.eligible(held,current,ports.now())&&!options.signal?.aborted;
     if(valid)candidate.release();
    }
    if(!valid){candidate.cancel();candidate=undefined;}
    else if(candidate.state()==="sent"&&!options.signal?.aborted){handoverCleanup=true;stopReason="code";break;}
   }
'''+s[b:]
change('   await ports.sleep(paceHostWardenV1(policy,{baseMilliseconds:observeOnly?policy.observeOnlyMilliseconds:tight?policy.tightMilliseconds:quiet?policy.quietMilliseconds:policy.calmMilliseconds,costMilliseconds:percentile(costs,0.5),tight}),options.signal);', '   await ports.sleep(Math.min(candidate===undefined?Infinity:1000,paceHostWardenV1(policy,{baseMilliseconds:observeOnly?policy.observeOnlyMilliseconds:tight?policy.tightMilliseconds:quiet?policy.quietMilliseconds:policy.calmMilliseconds,costMilliseconds:percentile(costs,0.5),tight})),options.signal);')
change('  candidate?.controller.abort();', '  if(stopReason!=="code")candidate?.cancel();')
change('if(isHostWardenV1("Lock",held)&&(held as {pid:number}).pid===process.pid)rmSync(lockFile,{force:true});', 'if(isHostWardenV1("Lock",held)&&(held as {pid:number;start:string}).pid===process.pid&&(held as {pid:number;start:string}).start===selfStart)rmSync(lockFile,{force:true});')
a=s.index('/** 🤝️ Starts one successor and accepts only its bounded private-pipe acknowledgment');b=s.index('\nlet digestMemory:',a)
s=s[:a]+'''/** 🤝️ Starts a private-channel successor while the current warden keeps its lock. */
export function spawnHostWardenSuccessorV1(options:Readonly<{owner:WardenOwnerV1;code:string;deadline:number;directory?:string;observe?:boolean;main?:string;within?:number}>):ReturnType<typeof createWardenOfferV1>|undefined{
 try{
  const directory=hostWardenDirectoryV1(options.directory);mkdirSync(directory,{recursive:true});
  const log=openSync(join(directory,POLICY.logFile),"a"),main=options.main??fileURLToPath(new URL(HOST_WARDEN_ENTRY_V1,import.meta.url)),args=[main,"--handover",String(options.owner.pid),...options.directory===undefined?[]:["--directory",options.directory],...options.observe?["--observe"]:[],...options.within===undefined?[]:["--within",String(options.within)]];
  try{
   const child=spawn(process.execPath,args,{cwd:OWN_WORKSPACE,detached:true,stdio:["ignore",log,log,"ipc"],windowsHide:true});
   if(child.pid===undefined){child.disconnect();return undefined;}
   const offer=createWardenOfferV1({pid:child.pid,live:()=>child.connected&&child.exitCode===null&&child.signalCode===null&&alive(child.pid!),send:(message,done)=>{child.send(message,error=>done(error??null));},disconnect:()=>{if(child.connected)child.disconnect();}},options.owner,options.code,options.deadline);
   child.on("message",message=>offer.receive(message));child.on("error",()=>offer.cancel());child.unref();return offer;
  }finally{closeSync(log);}
 }catch{return undefined;}
}
'''+s[b:]
loop=s
p=w/'⌨️main/🟦️.ts';m=p.read_text();main_original=m

def mainchange(a,b):
 global m
 n=m.count(a)
 if n!=1: raise RuntimeError(f'main anchor count {n}: {a[:100]}')
 m=m.replace(a,b)
mainchange('import {dirname} from "node:path";\nimport {writeSync} from "node:fs";', 'import {dirname,join} from "node:path";\nimport {readFileSync} from "node:fs";')
mainchange('import {defaultHostWardenPortsV1,runHostWardenLoopV1,spawnHostWardenSuccessorV1}', 'import {defaultHostWardenPortsV1,runHostWardenLoopV1,spawnHostWardenSuccessorV1,hostWardenCodeDigestV1,wardenProcessStartV1}')
mainchange('handoverAt=argv.indexOf("--handover"),readyAt=argv.indexOf("--ready-fd"),withinAt=', 'handoverAt=argv.indexOf("--handover"),withinAt=')
mainchange('const result=await runHostWardenLoopV1(', '''let handoverStart:string|undefined,handoverCode:string|undefined;
if(handoverAt>=0){
 const parent=Number(argv[handoverAt+1]);let lock:{pid?:unknown;start?:unknown};
 try{lock=JSON.parse(readFileSync(join(ports.directory,HOST_WARDEN_POLICY_V1.lockFile),"utf8"));}catch{process.exit(1);}
 if(watermark===undefined||!Number.isInteger(parent)||parent<=0||process.ppid!==parent||lock.pid!==parent||typeof lock.start!=="string"||lock.start.length===0||wardenProcessStartV1(parent,process.platform)!==lock.start||typeof process.send!=="function")process.exit(1);
 handoverStart=lock.start;handoverCode=hostWardenCodeDigestV1();
 const released=await new Promise<boolean>(resolve=>{
  let settled=false;const finish=(value:boolean)=>{if(settled)return;settled=true;clearTimeout(timer);process.off("message",message);process.off("disconnect",disconnected);resolve(value);};
  const message=(value:unknown)=>{if(typeof value==="object"&&value!==null&&Object.keys(value).length===1&&(value as {kind?:unknown}).kind==="warden-release-v1")finish(true);};
  const disconnected=()=>finish(false),timer=setTimeout(()=>finish(false),HOST_WARDEN_POLICY_V1.handoverWaitMilliseconds);
  process.on("message",message);process.once("disconnect",disconnected);
  try{process.send!({kind:"warden-ready-v1",pid:process.pid,parent,start:handoverStart,code:handoverCode},error=>{if(error)finish(false);});}catch{finish(false);}
 });
 if(!released)process.exit(1);
 process.once("disconnect",()=>{try{const held=JSON.parse(readFileSync(join(ports.directory,HOST_WARDEN_POLICY_V1.lockFile),"utf8"));if(held.pid===parent&&held.start===handoverStart)controller.abort();}catch{}});
}
const result=await runHostWardenLoopV1(''')
mainchange('...handoverAt>=0?{handover:Number(argv[handoverAt+1])}:{}','...handoverAt>=0?{handover:Number(argv[handoverAt+1]),handoverStart,handoverCode}:{}')
mainchange('...readyAt>=0&&argv[readyAt+1]==="3"?{ready:(code:string)=>{try{writeSync(3,JSON.stringify({pid:process.pid,code})+"\\n");}catch{}}}:{},successor:(code,signal)=>spawnHostWardenSuccessorV1({code,signal,observe,', 'successor:(owner,code,deadline)=>spawnHostWardenSuccessorV1({owner,code,deadline,observe,')
t=w/'🧪️tests/🧱️containment/🟦️.test.ts';tests=t.read_text();tests_original=tests
old='import {foreignHostMegabytesV1,readHostWardenGrantsV1,readHostWardenStateV1,runHostWardenLoopV1,spawnHostWardenSuccessorV1,type HostWardenPortsV1} from "../../🔁️loop/🟦️.ts";'
new=old+'\nimport {createWardenOfferV1,type WardenOwnerV1} from "../../🤝️handover/🟦️.ts";'
if tests.count(old)!=1:raise RuntimeError('containment import moved')
tests=tests.replace(old,new)
a=tests.index('test("MOUNTED: a warden whose sources changed');b=tests.index('\ntest("the footprint tool failing',a)
tests=tests[:a]+'''const handoverCode="0123456789abcdef",otherHandoverCode="fedcba9876543210";
const fakeOffer=(owner:WardenOwnerV1,code:string,deadline:number,options:Readonly<{ready?:boolean;alive?:()=>boolean;cancel?:()=>void}>={})=>{
 const offer=createWardenOfferV1({pid:20,live:options.alive??(()=>true),send:(_message,done)=>done(null),disconnect:options.cancel??(()=>{})},owner,code,deadline);
 if(options.ready!==false)offer.receive({kind:"warden-ready-v1",pid:20,parent:owner.pid,start:owner.start,code});return offer;
};

test("MOUNTED: a warden retains its lock until its exact successor is ready",async()=>{
 const base=mkdtempSync(join(tmpdir(),"warden-handover-")),directory=join(base,"warden");mkdirSync(directory,{recursive:true});let successors=0;
 const ports=portsOf(directory,()=>rows([row(60,1,50,"/usr/bin/runner")]),()=>calm,[],[]);mkdirSync(join(base,"grants"),{recursive:true});writeFileSync(join(base,"grants","a.json"),JSON.stringify({id:"a",pid:60,reservedMegabytes:100}));
 const result=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports,policy:{...policy,codeCheckMilliseconds:1},tables,code:"0000000000000000",sources:()=>handoverCode,successor:(owner,wanted,deadline)=>{successors++;expect(JSON.parse(readFileSync(join(directory,"lock.json"),"utf8"))).toEqual(owner);return fakeOffer(owner,wanted,deadline);}});
 expect(result.reason).toBe("code");expect(successors).toBe(1);
});

test("a failed candidate leaves the holder sampling with its lock",async()=>{
 const base=mkdtempSync(join(tmpdir(),"warden-invalid-successor-")),directory=join(base,"warden");mkdirSync(directory,{recursive:true});let samples=0;
 const ports=portsOf(directory,()=>rows([row(60,1,50,"/usr/bin/runner")]),()=>{samples++;return calm;},[],[]);
 const result=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports,policy:{...policy,codeCheckMilliseconds:1,idleMilliseconds:60000},tables,code:"0000000000000000",sources:()=>handoverCode,maxTicks:8,successor:()=>undefined});
 expect(result.reason).toBe("limit");expect(samples).toBeGreaterThan(1);
});

test("a candidate lost during cleanup never releases the holder",async()=>{
 const base=mkdtempSync(join(tmpdir(),"warden-cleanup-loss-")),directory=join(base,"warden");mkdirSync(directory,{recursive:true});let alive=true,samples=0,after=0;
 const ports=portsOf(directory,()=>rows([]),()=>{samples++;return calm;},[],[]),watermark={tick:()=>{if(!alive)after++;},busy:()=>false,stop:async(options?:{detach?:boolean})=>{if(options?.detach)alive=false;}};
 const result=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports,policy:{...policy,codeCheckMilliseconds:0,idleMilliseconds:60000},tables,code:"0000000000000000",sources:()=>handoverCode,maxTicks:4,watermark,successor:(owner,wanted,deadline)=>fakeOffer(owner,wanted,deadline,{alive:()=>alive})});
 expect(result.reason).toBe("limit");expect(samples).toBe(4);expect(after).toBeGreaterThan(0);
});

test("a slow candidate never blocks sampling and is cancelled on shutdown",async()=>{
 const base=mkdtempSync(join(tmpdir(),"warden-slow-successor-")),directory=join(base,"warden");mkdirSync(directory,{recursive:true});let samples=0,cancelled=false;
 const ports=portsOf(directory,()=>rows([]),()=>{samples++;return calm;},[],[]);
 const result=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports,policy:{...policy,codeCheckMilliseconds:0,idleMilliseconds:60000},tables,code:"0000000000000000",sources:()=>handoverCode,maxTicks:4,successor:(owner,wanted,deadline)=>fakeOffer(owner,wanted,deadline,{ready:false,cancel:()=>{cancelled=true;}})});
 expect(result.reason).toBe("limit");expect(samples).toBe(4);expect(cancelled).toBe(true);
});

test("handover decisions match the language-neutral corpus and independent oracle",async()=>{
 const oracle=Bun.spawnSync([testPythonV1()??Bun.which("python3")??"python3","-I",fileURLToPath(new URL("./🧫️handover/🐍️.py",import.meta.url))]);expect(oracle.exitCode).toBe(0);const expected=JSON.parse(oracle.stdout.toString()) as string[];
 for(const [index,row] of handoverCases.cases.entries()){
  const base=mkdtempSync(join(tmpdir(),"warden-handover-case-")),directory=join(base,"warden");mkdirSync(directory,{recursive:true});let reads=0;
  const ports=portsOf(directory,()=>rows([]),()=>calm,[],[]);
  const result=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports,policy:{...policy,codeCheckMilliseconds:0,idleMilliseconds:60000},tables,code:"0000000000000000",maxTicks:4,sources:()=>row.same?handoverCode:(++reads===1?handoverCode:otherHandoverCode),successor:(owner,wanted,deadline)=>fakeOffer(owner,wanted,deadline,{ready:row.ready,alive:()=>row.alive})});
  expect(expected[index],row.name).toBe(row.reason);expect(result.reason,row.name).toBe(row.reason);
 }
});

test("the private IPC accepts only its own live child and expected digest",async()=>{
 const base=mkdtempSync(join(tmpdir(),"warden-ipc-")),directory=join(base,"warden"),main=fileURLToPath(new URL("../../🤝️handover/🧪️tests/child.ts",import.meta.url));mkdirSync(directory,{recursive:true});
 const owner={pid:process.pid,start:"fixture-start"};writeFileSync(join(directory,"lock.json"),JSON.stringify(owner));const deadline=Date.now()+1500;
 const offer=spawnHostWardenSuccessorV1({directory:base,main,owner,code:handoverCode,deadline});expect(offer).toBeDefined();
 while(Date.now()<deadline&&!offer!.eligible(owner,handoverCode,Date.now()))await Bun.sleep(10);
 expect(offer!.eligible(owner,handoverCode,Date.now())).toBe(true);expect(offer!.eligible(owner,otherHandoverCode,Date.now())).toBe(false);offer!.cancel();
});
''' + tests[b:]
if '--apply' in sys.argv:
 if (w/'🔁️loop/🟦️.ts').read_text()!=original or p.read_text()!=main_original or t.read_text()!=tests_original:raise RuntimeError('live source changed while preparing')
 (w/'🔁️loop/🟦️.ts').write_text(loop);p.write_text(m);t.write_text(tests)
 print('applied exact loop, main and containment test')
else: print('all loop, main and containment anchors validated; no live writes')
