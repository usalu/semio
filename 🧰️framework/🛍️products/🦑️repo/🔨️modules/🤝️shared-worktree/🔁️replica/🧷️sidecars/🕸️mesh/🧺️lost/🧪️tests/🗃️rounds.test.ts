/** 🗃️ Contract: the gate verb `lost` lists and reads the rounds the replica set aside under `.cache/f/lost` (paged by round name, with a lower bound on the write time) without following a link or leaving that folder, every other protected folder stays protected, and the emergency cleanup and `pruneLostV1` remove a round only when it is old and its sha256 is proven published (a blob of the store or named by its journal); the vectors of the JSON fixture are language-agnostic and the Python oracle replays them with `os`, `hashlib` and `re` only.
 * @see ../🟨️.mjs
 * @see ./🧫️fixtures/🗃️rounds.json */
import{afterEach,expect,test}from"bun:test";
import{existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,symlinkSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{Readable}from"node:stream";
import{lostListV1,lostPathVerdictV1,lostReadV1,lostRoundReadV1,lostRoundsV1,lostSweepV1}from"../🟨️.mjs";
import{meshGateVerdictV1,meshGateVersionV1,meshLostV1,meshNoticeV1,meshPolicyV1,meshSchemaV1}from"../../🟨️.mjs";
import{reclaimLeftoversV1,reclaimLostVerdictV1,reclaimPortsV1}from"../../🚨️emergency/🧽️reclaim/🟨️.mjs";
import{emergencyPortsV1}from"../../🚨️emergency/🟨️.mjs";
import{LOST_PROOF_POLICY_V1,lostRoundVerdictV1,publishedDigestsV1,pruneLostV1}from"../../../../../🛡️resilience/🟦️.ts";
import{LOST_LAYOUT_POLICY_V1}from"../../../../🗃️lost-layout/🟦️.ts";
import type{ReclaimPortsV1,ReclaimRequestV1,ReclaimRowV1}from"../../🚨️emergency/🧽️reclaim/🟨️.d.mts";
import vectors from"./🧫️fixtures/🗃️rounds.json"with{type:"json"};

type Round=(typeof vectors.rounds)[number];
type Kept=(typeof vectors.cleanup.rounds)[number];
const GIB=2**30,policy=vectors.policy,scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=():string=>{const path=mkdtempSync(join(tmpdir(),"semio-rounds-"));scratch.push(path);return path;};
const put=(path:string,text:string):void=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
const stamp=(path:string,ms:number):void=>{const time=new Date(ms);utimesSync(path,time,time);};
const lostOf=(root:string):string=>join(root,".cache","f","lost");
const manifestOf=(round:{path:string;hlc:string;origin:string;file:string;bytes:number;sha256:string}):string=>JSON.stringify({version:1,path:round.path,hlc:round.hlc,origin:round.origin,name:round.file,bytes:round.bytes,sha256:round.sha256});

function listing():string{
 const root=temporary(),base=lostOf(root);
 put(join(root,"secret-outside.txt"),"OUTSIDE");put(join(base,"secret.txt"),"SECRET");
 put(join(root,"elsewhere","f8.txt"),"theta");
 for(const round of vectors.rounds as Round[]){
  const folder=join(base,round.name),manifest=join(folder,".lost.json");
  if(round.kind==="link-folder"){put(join(root,"elsewhere",".lost.json"),manifestOf(round));mkdirSync(base,{recursive:true});symlinkSync(join(root,"elsewhere"),folder);continue;}
  mkdirSync(folder,{recursive:true});
  if(round.kind==="link-file")symlinkSync(join(root,"secret-outside.txt"),join(folder,round.file));else put(join(folder,round.file),round.content);
  if(round.kind==="valid"||round.kind==="link-file")put(manifest,manifestOf(round));
  if(round.kind==="bad-json")put(manifest,"{not json");
  if(round.kind==="name-traversal")put(manifest,manifestOf({...round,file:"../secret.txt"}));
  stamp(folder,round.written);
 }
 for(const name of vectors.foreign)if(name==="notes.txt")put(join(base,name),"x");else mkdirSync(join(base,name),{recursive:true});
 return root;
}

test("the verb is closed, enabled for one JSON request and shipped with a new gate version; the shared policies agree",()=>{
 for(const row of vectors.closedVerbs.gate){const verdict=meshGateVerdictV1(row.command);expect({ok:verdict.ok,reason:verdict.reason}).toEqual({ok:row.ok,reason:(row as {reason?:string}).reason});}
 expect(meshPolicyV1.verbs.lost).toEqual({enabled:true,arguments:"none",input:"json"});
 expect(meshSchemaV1.definitions.Verb.enum).toContain("lost");
 expect(meshPolicyV1.gateVersion).toBe(meshGateVersionV1);
 expect(meshPolicyV1.lost.protected).toEqual([".git",".cache"]);
 expect(meshPolicyV1.lost.rounds.folderPattern).toBe(policy.rounds.folderPattern);
 const {description:_,...proof}=meshPolicyV1.disk.emergency.lostProof as Record<string,unknown>;
 expect({...LOST_PROOF_POLICY_V1}).toEqual(proof);
 expect(LOST_PROOF_POLICY_V1.manifest).toBe(LOST_LAYOUT_POLICY_V1.manifestName);
 expect(meshPolicyV1.lost.layout.manifestName).toBe(LOST_LAYOUT_POLICY_V1.manifestName);
 expect(meshPolicyV1.lost.directory).toBe(LOST_LAYOUT_POLICY_V1.directory);
 expect(meshPolicyV1.disk.emergency.lost.directory).toBe(LOST_LAYOUT_POLICY_V1.directory);
 for(const key of ["lost.rounds-listed","lost.rounds-read","mesh.emergency-lost-unpublished","mesh.emergency-lost-store-unreadable","mesh.emergency-lost-scan-timed-out","mesh.emergency-lost-no-manifest","mesh.emergency-lost-unproven"]){
  const notice=meshNoticeV1(key,{rounds:1,directory:"d",files:1,bytes:2,refused:0,rest:0,count:"3",size:"1 MiB",name:".cache/f/lost",samples:"a, b"});
  expect(notice.en,key).not.toContain("{");expect(notice.de,key).not.toContain("{");expect(notice.en).not.toBe(notice.de);
 }
});

test("the listing answers every vector: order, paging by round name, the lower time bound, broken rounds with their error and nothing from folders that are not rounds",()=>{
 const root=listing();
 for(const row of vectors.list){
  const answer=lostRoundsV1(root,row.request,policy as never);
  expect({rows:answer.rows,next:answer.next},row.id).toEqual(row.expected);
 }
 const names=lostRoundsV1(root,{limit:4},policy as never).rows.map(item=>item.round);
 for(const foreign of vectors.foreign)expect(names).not.toContain(foreign);
});

test("reading by round name answers every vector, within the size limits, and never takes a path",()=>{
 const root=listing();
 for(const row of vectors.read)expect(lostRoundReadV1(root,row.rounds,policy as never),row.id).toEqual({version:1,...row.expected});
});

test("the path stays protected: no link is followed (the folder, the lost directory, `.cache`, the kept file), a manifest cannot name another file, and the other verbs still refuse `.cache`",()=>{
 const root=listing();
 for(const setup of vectors.protectedSetups){
  const dir=temporary();
  if(setup.setup==="cache-link"){put(join(dir,"real","f","lost","x"),"x");symlinkSync(join(dir,"real"),join(dir,".cache"));}
  if(setup.setup==="lost-link"){put(join(dir,"real","x"),"x");mkdirSync(join(dir,".cache","f"),{recursive:true});symlinkSync(join(dir,"real"),lostOf(dir));}
  if(setup.setup==="lost-file")put(lostOf(dir),"x");
  expect(lostRoundsV1(dir,{},policy as never).error,setup.id).toBe(setup.expectList);
  expect(lostRoundReadV1(dir,[vectors.rounds[0].name],policy as never).rows[0].error,setup.id).toBe(setup.expectRead);
 }
 for(const path of [".cache",".cache/f",".cache/f/lost",`.cache/f/lost/${vectors.rounds[0].name}/a.txt`,".git/config",".CACHE/f"])expect(lostPathVerdictV1(path,meshPolicyV1.lost as never),path).toBe("protected");
 const shipped=meshPolicyV1.lost as never,rows=lostListV1(root,[".cache",".cache/f",".cache/f/lost"],shipped).rows;
 expect(rows.map(row=>(row as {error?:string}).error)).toEqual(["protected","protected","protected"]);
 expect(lostReadV1(root,[`.cache/f/lost/${vectors.rounds[0].name}/a.txt`],shipped).rows[0]).toEqual({path:`.cache/f/lost/${vectors.rounds[0].name}/a.txt`,error:"protected"});
 expect(lostSweepV1(root,"1700000000000-test",[{path:`.cache/f/lost/${vectors.rounds[0].name}/a.txt`}],shipped,{tracked:()=>new Set()}).refused).toBe(1);
 expect(existsSync(join(lostOf(root),vectors.rounds[0].name,"a.txt"))).toBe(true);
});

test("the gate verb answers a list and a read from the worktree named by the entry directory, bilingual and read-only",async()=>{
 const root=listing(),entry=temporary(),before=readdirSync(lostOf(root)).sort(),saved=process.env.SEMIO_FLEET_ENTRY_DIR;
 put(join(entry,"entry.json"),JSON.stringify({worktree:root}));process.env.SEMIO_FLEET_ENTRY_DIR=entry;
 try{
  const ask=(request:unknown)=>meshLostV1(Readable.from([Buffer.from(JSON.stringify(request))]) as never,"linux");
  const listed=await ask({sinceMs:1700000500000,limit:2}) as {rows:{round:string}[];next:string;notice:{en:string;de:string}};
  expect(listed.rows.map(row=>row.round)).toEqual([vectors.rounds[0].name,vectors.rounds[5].name]);expect(listed.next).toBe(vectors.rounds[5].name);
  expect(listed.notice.en).toContain("2 rounds");expect(listed.notice.de).toContain("2 ");
  const read=await ask({op:"read",rounds:[vectors.rounds[0].name]}) as {rows:{base64:string;verified:boolean}[];notice:{en:string}};
  expect(Buffer.from(read.rows[0].base64,"base64").toString("utf8")).toBe("alpha");expect(read.rows[0].verified).toBe(true);expect(read.notice.en).toContain("1 set-aside");
  await expect(ask({op:"delete"})).rejects.toThrow();
  expect(readdirSync(lostOf(root)).sort()).toEqual(before);
 }finally{if(saved===undefined)delete process.env.SEMIO_FLEET_ENTRY_DIR;else process.env.SEMIO_FLEET_ENTRY_DIR=saved;}
});

test("the verdict on a round plays the shared vectors in both implementations",()=>{
 for(const row of vectors.cleanup.verdicts){
  const input={nowMs:row.nowMs,writtenMs:row.writtenMs,whole:row.whole,digest:row.digest,bytes:row.bytes,fileBytes:row.fileBytes,proof:row.proof as never};
  expect(reclaimLostVerdictV1(input,row.limitMs),row.id).toBe(row.expect);
  expect(lostRoundVerdictV1(input,row.limitMs),row.id).toBe(row.expect);
 }
});

function cleanup(reachable:boolean):string{
 const root=temporary(),store=join(root,"store"),base=lostOf(root);
 put(join(root,".cache","f","machine.json"),JSON.stringify({storeRoot:reachable?store:join(root,"unmounted-store"),origin:"g1-m06"}));
 mkdirSync(join(store,"v1","blobs"),{recursive:true});
 for(const round of vectors.cleanup.rounds as Kept[])if((round.where==="blob"||round.where==="both")&&round.sha256!=="")put(join(store,"v1","blobs",round.sha256.slice(0,2),round.sha256),round.content);
 const journal=vectors.cleanup.store.events.map(event=>({version:1,hlc:"1699000000000-000000-g1-m01",path:"p.txt",bytes:3,executable:false,kind:"file",...event}));
 put(join(store,"v1","origins",vectors.cleanup.store.origin,"segments","000000000001.jsonl"),`${journal.map(line=>JSON.stringify(line)).join("\n")}\n`);
 for(const round of vectors.cleanup.rounds as Kept[]){
  const folder=join(base,round.name),file=join(folder,round.file);
  put(file,round.content);
  if(round.kind!=="no-manifest")put(join(folder,".lost.json"),manifestOf(round));
  if(round.kind!=="no-manifest")stamp(join(folder,".lost.json"),round.written);
  stamp(file,round.written);stamp(folder,round.written);
 }
 return root;
}
const emergency=meshPolicyV1.disk.emergency;
function clean(root:string,scenario:string):{rows:ReclaimRowV1[];left:string[]}{
 const used=scenario==="timeout"?{...emergency,lostProof:{...emergency.lostProof,milliseconds:0}}:emergency,rows:ReclaimRowV1[]=[];
 const ports={...reclaimPortsV1(emergencyPortsV1(used,()=>2*GIB),used),open:()=>[],free:()=>2*GIB} as ReclaimPortsV1;
 const request:ReclaimRequestV1={policy:used as never,home:root,worktree:root,platform:"linux",floorBytes:24*GIB,targetBytes:100*GIB,nowMs:vectors.cleanup.nowMs,deadline:Date.now()+60_000};
 reclaimLeftoversV1(request,ports,row=>rows.push(row));
 return {rows,left:readdirSync(lostOf(root)).sort()};
}

test("the emergency cleanup removes only old rounds whose content is published and says why it kept the others, in both languages",()=>{
 for(const [scenario,verdicts] of Object.entries(vectors.cleanup.scenarios)){
  const root=cleanup(scenario!=="unreachable"),{rows,left}=clean(root,scenario),names=Object.keys(verdicts).sort();
  expect(left,scenario).toEqual(names.filter(name=>(verdicts as Record<string,string>)[name]!=="take"));
  const spared=new Map<string,number>();
  for(const verdict of Object.values(verdicts as Record<string,string>))if(verdict!=="take"&&verdict!=="young")spared.set(verdict,(spared.get(verdict)??0)+1);
  const kept=rows.filter(row=>row.kind==="lost"&&row.state==="kept"&&row.id.startsWith("lost-"));
  expect(Object.fromEntries(kept.map(row=>[row.key.replace("mesh.emergency-lost-",""),Number(row.params.count)])),scenario).toEqual(Object.fromEntries(spared));
  for(const row of kept){const notice=meshNoticeV1(row.key,row.params);expect(notice.en).not.toContain("{");expect(notice.de).not.toContain("{");expect(notice.en).not.toBe(notice.de);}
  const removed=names.length-left.length;
  expect(rows.find(row=>row.id==="lost")?.params.removed??"0",scenario).toBe(String(removed));
 }
});

test("the emergency cleanup does nothing to the rounds of a dry run and a floor that is met",()=>{
 const root=cleanup(true),used=emergency,ports={...reclaimPortsV1(emergencyPortsV1(used,()=>200*GIB),used),open:()=>[],free:()=>200*GIB} as ReclaimPortsV1;
 const before=readdirSync(lostOf(root)).sort(),rows:ReclaimRowV1[]=[];
 expect(reclaimLeftoversV1({policy:used as never,home:root,worktree:root,platform:"linux",floorBytes:24*GIB,targetBytes:100*GIB,nowMs:vectors.cleanup.nowMs,deadline:Date.now()+60_000},ports,row=>rows.push(row)).active).toBe(false);
 expect(readdirSync(lostOf(root)).sort()).toEqual(before);
 const dry={...reclaimPortsV1(emergencyPortsV1(used,()=>2*GIB),used),open:()=>[],free:()=>2*GIB} as ReclaimPortsV1;
 reclaimLeftoversV1({policy:used as never,home:root,worktree:root,platform:"linux",floorBytes:24*GIB,targetBytes:100*GIB,nowMs:vectors.cleanup.nowMs,deadline:Date.now()+60_000,dryRun:true},dry,row=>rows.push(row));
 expect(readdirSync(lostOf(root)).sort()).toEqual(before);
});

test("pruneLostV1 follows the same rule: a published old round goes, an unpublished, young, unproven or unprovable one stays",async()=>{
 for(const scenario of ["ok","unreachable"] as const){
  const root=cleanup(scenario==="ok"),verdicts=vectors.cleanup.scenarios[scenario] as Record<string,string>;
  const removed=await pruneLostV1(lostOf(root),{now:vectors.cleanup.nowMs,retainMs:vectors.cleanup.limitMs,maxEntries:100});
  const wanted=Object.keys(verdicts).filter(name=>verdicts[name]==="take");
  expect(removed,scenario).toBe(wanted.length);
  expect(readdirSync(lostOf(root)).sort(),scenario).toEqual(Object.keys(verdicts).sort().filter(name=>verdicts[name]!=="take"));
 }
 const root=cleanup(true),sha=(vectors.cleanup.rounds as Kept[])[1].sha256,blobOnly=(vectors.cleanup.rounds as Kept[])[0].sha256;
 expect((await publishedDigestsV1(join(root,"store"),new Set([sha]),Date.now()-1)).state).toBe("timed-out");
 expect((await publishedDigestsV1(join(root,"store"),new Set([sha]),Date.now()+10_000)).found.has(sha)).toBe(true);
 expect((await publishedDigestsV1(join(root,"store"),new Set([blobOnly]),Date.now()+10_000)).found.size).toBe(0);
 expect((await publishedDigestsV1(join(root,"store"),new Set(["d".repeat(64)]),Date.now()+10_000)).state).toBe("complete");
 expect((await publishedDigestsV1(join(root,"missing"),new Set([sha]),Date.now()+10_000)).state).toBe("store-unreadable");
});
