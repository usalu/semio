/** 🧒️ Contract: every collection request runs in a fresh child process of the code on disk at that moment, so a host that started hours ago never runs old collector code; the child's reports and beats reach the host live, its failure (also a busy CAS with its lock) and its cancellation are answered, and the real entry answers an unknown class.
 * @see ../🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{spawnSync}from"node:child_process";
import vectors from"./relay.json" with {type:"json"};
import{isolatedFleetCollectorV1,runIsolatedFleetCollectChildV1}from"../🟦️.ts";
import{FleetCollectCasBusyV1}from"../../🟦️.ts";
import{cacheHostFleetCollectorsV1,isolatedFleetCollectorsV1,liveFleetCollectEntryV1}from"../../🔌️real/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const MAIN=join(import.meta.dir,"..","🟦️.ts");
const dir=()=>{const path=mkdtempSync(join(tmpdir(),"isolated-collect-"));scratch.push(path);return path;};
const entry=(root:string,version:string,body:string)=>{const file=join(root,"entry.ts");writeFileSync(file,`import{runIsolatedFleetCollectChildV1}from${JSON.stringify(MAIN)};
const version=${JSON.stringify(version)};const spec=JSON.parse(process.argv[2]!),controller=new AbortController();process.on("SIGTERM",()=>controller.abort());
${body}
process.exit(await runIsolatedFleetCollectChildV1(spec,collectors,line=>{process.stdout.write(JSON.stringify(line)+"\\n");},controller.signal));`);return file;};
const run=(file:string,dryRun=false,signal=new AbortController().signal)=>{const reports:string[]=[];let beats=0;return isolatedFleetCollectorV1({spec:{class:"x",root:"/w"},entry:file,environment:{}})({dryRun,signal,report:line=>reports.push(line),advance:()=>{beats++;}}).then(outcome=>({outcome,reports,beats}));};

test("each request starts a fresh child, so an edit of the collector between two requests is the code of the second one",async()=>{
 const root=dir(),body='const collectors={x:async({dryRun,report,advance}:any)=>{report("running "+version+" "+spec.class+" "+spec.root+" "+dryRun);advance();return{bytes:7,kept:[{reason:"r",count:1,bytes:1}]};}};';
 const first=await run(entry(root,"one",body),true),second=await run(entry(root,"two",body));
 expect(first.reports).toEqual(["running one x /w true"]);expect(second.reports).toEqual(["running two x /w false"]);
 expect([first.beats,second.beats]).toEqual([1,1]);expect(second.outcome).toEqual({bytes:7,kept:[{reason:"r",count:1,bytes:1}]});
});

test("a failure, a busy CAS with its lock and a child without an answer are the answer of the class",async()=>{
 const root=dir();
 await expect(run(entry(root,"v",'const collectors={x:async()=>{throw new Error("disk exploded");}};'))).rejects.toThrow("disk exploded");
 const busy=await run(entry(root,"v",`import{FleetCollectCasBusyV1}from${JSON.stringify(join(import.meta.dir,"..","..","🟦️.ts"))};const collectors={x:async()=>{throw new FleetCollectCasBusyV1({pid:42,beatMs:5,role:"cache"});}};`)).catch(error=>error);
 expect(busy).toBeInstanceOf(FleetCollectCasBusyV1);expect((busy as FleetCollectCasBusyV1).casLock).toEqual(new FleetCollectCasBusyV1({pid:42,beatMs:5,role:"cache"}).casLock);
 await expect(run(entry(root,"v",'const collectors={};process.exit(3);'))).rejects.toThrow("without an answer");
});

test("the signal ends the child and the class answers the cancellation",async()=>{
 const root=dir(),file=entry(root,"v",'const collectors={x:async({signal}:any)=>{await new Promise((_,reject)=>signal.addEventListener("abort",()=>reject(new Error("aborted"))));return{bytes:0};}};'),controller=new AbortController();
 const pending=run(file,false,controller.signal).catch(error=>error);
 setTimeout(()=>controller.abort(new Error("withdrawn")),700);
 expect(((await pending) as Error).message).toBe("withdrawn");
});

test("an unknown class is a typed failure of the child",async()=>{
 const lines:unknown[]=[];
 expect(await runIsolatedFleetCollectChildV1({class:"nope",dryRun:true,root:"/w"},{},line=>lines.push(line),new AbortController().signal)).toBe(1);
 expect(JSON.stringify(lines)).toContain("unknown class nope");
});

test("the child program is the one of the live checkout, not the one of the old snapshot the host started from",()=>{
 const root=dir(),sealed=join(root,"units","sealed","old","🧰️framework","x","entry.ts"),live=join(root,"🧰️framework","x","entry.ts");
 expect(liveFleetCollectEntryV1(root,sealed),"no live file: the host's own copy").toBe(sealed);
 mkdirSync(join(root,"🧰️framework","x"),{recursive:true});writeFileSync(live,"export {};");
 expect(liveFleetCollectEntryV1(root,sealed)).toBe(live);
 expect(liveFleetCollectEntryV1(root,"/elsewhere/entry.ts")).toBe("/elsewhere/entry.ts");
});

test("an outcome counts only when the child exits successfully",async()=>{
 const oracle=spawnSync("python3",["-I","-c",'import json,sys; print(json.dumps(["success" if x["exit"] == 0 and x["outcome"] else "failure" for x in json.loads(sys.argv[1])]))',JSON.stringify(vectors)],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(vectors.map(row=>row.expected));
 for(const row of vectors){
  const file=join(dir(),"raw.ts");writeFileSync(file,`${row.outcome?'process.stdout.write(JSON.stringify({outcome:{bytes:7}})+"\\n");':""}process.exit(${row.exit});`);
  const result=await run(file).then(()=>"success",()=>"failure");expect(result,row.id).toBe(row.expected);
 }
});

test("a failed spawn is reported after the child closes",async()=>{
 const collector=isolatedFleetCollectorV1({spec:{class:"x",root:"/w"},entry:"unused",program:join(dir(),"missing-executable"),environment:{}});
 await expect(collector({dryRun:false,signal:new AbortController().signal,report:()=>{},advance:()=>{}})).rejects.toThrow();
});

test("the collectors of the cache host run in child processes too, one per class of its own CAS root",()=>{
 const root=dir(),isolated=isolatedFleetCollectorsV1({root,environment:{},cacheHostCasRoot:join(root,"cas"),home:root});
 expect(Object.keys(isolated).sort()).toEqual(Object.keys(cacheHostFleetCollectorsV1(join(root,"cas"),root)).sort());
 for(const name of Object.keys(isolated))expect(isolated[name]).not.toBe(cacheHostFleetCollectorsV1(join(root,"cas"),root)[name]);
});

test("the child learns that nobody asked for the run, and only then",async()=>{
 const file=entry(dir(),"v",'const collectors={x:async({unattended}:any)=>({bytes:unattended===true?1:0})};'),collector=isolatedFleetCollectorV1({spec:{class:"x",root:"/w"},entry:file,environment:{}}),request={dryRun:false,signal:new AbortController().signal,report:()=>undefined,advance:()=>undefined};
 expect((await collector({...request,unattended:true})).bytes).toBe(1);expect((await collector(request)).bytes).toBe(0);
});
