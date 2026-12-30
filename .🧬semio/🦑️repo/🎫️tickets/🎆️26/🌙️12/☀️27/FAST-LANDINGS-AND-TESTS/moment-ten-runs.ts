/** 🔟️ Promote runs on an invented workspace while two unrelated files of its closure are rewritten: how many publish, how long each takes, and whether each published set existed at one moment by the writer's own record.
 * Usage: cd /tmp && BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 ~/Library/Caches/semio/runtimes/bun/<hash>/bun "<T>/moment-ten-runs.ts" <tree: live checkout, or an overlay that holds the stage> [runs=10] [everyMs=100] [slowMs=1000]
 * The writer writes every `everyMs` (100 stands for the 5 s of the hub, so 1:50) and syntax and load each wait `slowMs` (1000 stands for 50 s). The proof is the tree's `sealedMomentV1` over a fixture capture; `primeSealedMomentV1` and the real closures are not exercised (`moment-time.ts` times those). */
import{appendFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,writeFileSync}from"node:fs";
import{createHash}from"node:crypto";
import{tmpdir}from"node:os";
import{join,resolve}from"node:path";

const sha=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex"),FILES=["tool/data.json","tool/other.json"]as const;
const write=(root:string,path:string,value:number):string=>{const text=JSON.stringify({x:value}),target=join(root,path);writeFileSync(target+".tmp",text);renameSync(target+".tmp",target);return sha(text);};
if(process.argv[2]==="--writer"){
 const[root,every,log]=process.argv.slice(3) as[string,string,string];
 for(let value=1;existsSync(root)&&!existsSync(log+".stop");value++){
  for(const path of FILES){const before=Date.now(),digest=write(root,path,value);appendFileSync(log,JSON.stringify({path,digest,before,after:Date.now()})+"\n");}
  await Bun.sleep(Number(every));
 }
 process.exit(0);
}
const[treeArgument,runsArgument="10",everyArgument="100",slowArgument="1000"]=process.argv.slice(2);
if(!treeArgument)throw Error("usage: moment-ten-runs.ts <tree> [runs] [everyMs] [slowMs]");
const scratch=mkdtempSync(join(tmpdir(),"moment-runs-"));
process.env.SEMIO_TEST_ARTIFACT_DIR=scratch;process.env.SEMIO_MACHINE_STATE_DIRECTORY=join(scratch,"state");process.env.SEMIO_HOST_CAPACITY_DIRECTORY=join(scratch,"capacity");mkdirSync(join(scratch,"state"),{recursive:true});
const library=join(resolve(treeArgument),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),sealed=join(library,"🏗️build/🏛️sealed"),session=join(library,"⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts");
const{startImplementationV1}=await import(join(sealed,"🚦️trampoline/🟦️.ts")),{readSealedPointerV1,sealedEntryOfV1}=await import(join(sealed,"🟦️.ts")),{commitStagedSealedV1,resolveSealedImplementationV1,specifiersOfV1}=await import(join(sealed,"📤️promotion/🟦️.ts")),{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}=await import(join(sealed,"🧪️tests/🧫️fixtures/🟦️.ts")),{withNxAuthorizerReadSessionV1}=await import(session);
const proof=existsSync(join(sealed,"🕰️moment/🟦️.ts"))?(await import(join(sealed,"🕰️moment/🟦️.ts"))).sealedMomentV1:undefined,policy={...testPolicyV1,settleMilliseconds:Math.round(1500/50)};

for(let run=1;run<=Number(runsArgument);run++){
 const root=makeFixtureWorkspaceV1("A",scratch),log=join(scratch,"writes-"+run+".jsonl"),entryFile=join(root,"tool/entry.ts");
 writeFileSync(entryFile,readFileSync(entryFile,"utf8").replace('import d from"./data.json"with{type:"json"};','import d from"./data.json"with{type:"json"};import e from"./other.json"with{type:"json"};'));
 const initial=new Map<string,string>(FILES.map(path=>[path,write(root,path,0)]));
 const entry=sealedEntryOfV1(root,fixtureEntryV1,policy),capture=fixtureCaptureV1(root),options={policy,loader:fixtureLoaderV1,capture,environment:{SEMIO_LANGUAGE:"en"}};
 await resolveSealedImplementationV1(root,entry,options);
 const before=readSealedPointerV1(entry).digest;
 setFixtureTreeV1(root,"B");
 const writer=Bun.spawn([process.execPath,import.meta.path,"--writer",root,everyArgument,log],{stdout:"ignore",stderr:"inherit"});
 while(!existsSync(log))await Bun.sleep(10);
 const began=Date.now(),held=(generation:unknown,body:()=>Promise<unknown>)=>generation?withNxAuthorizerReadSessionV1(generation,body):body();
 let exit=1;
 try{
  process.exitCode=0;
  await startImplementationV1(root,["repo","run","os-hub-ts:two-client-e2e"],{SEMIO_LANGUAGE:"en",SEMIO_REPO_SEAL:"promote"},{
   entry:fixtureEntryV1,policy,promotionCapacity:async(admitted:unknown,_write:unknown,signal:AbortSignal|undefined,work:Function)=>work(admitted,signal??new AbortController().signal),
   ...proof?{moment:async(workspace:string,_entries:unknown,_environment:unknown,generation:any,signal:AbortSignal)=>proof({root:workspace,cache:generation.files,signal,rounds:policy.promotion.moment.rounds,milliseconds:policy.promotion.moment.milliseconds,specifiers:(path:string,text:string)=>specifiersOfV1(path,text,policy),pause:()=>Bun.sleep(policy.settleMilliseconds),capture:async()=>{generation.listings.clear();generation.kinds.clear();await withNxAuthorizerReadSessionV1(generation,()=>capture(signal));}})}:{},
   promote:async(_root:string,_entry:string,environment:NodeJS.ProcessEnv,say:unknown,stage:boolean|undefined,generation:unknown,demand:any)=>resolveSealedImplementationV1(root,entry,{...options,environment,write:say,stage,generation:generation!==undefined,...demand,capture:(signal:AbortSignal)=>held(generation,()=>capture(signal)),step:async(name:string)=>{if(name==="validate"||name==="load")await Bun.sleep(Number(slowArgument));}}) as never,
   commit:async(_root:string,_entry:string,staged:unknown,environment:NodeJS.ProcessEnv,say:unknown,tested:unknown)=>commitStagedSealedV1(root,entry,staged,{policy,environment,write:say,tested}) as never});
  exit=Number(process.exitCode??0);
 }catch(error){console.error(String((error as Error)?.stack??error));}
 finally{process.exitCode=0;}
 const milliseconds=Date.now()-began;
 writeFileSync(log+".stop","");await writer.exited;
 const pointer=readSealedPointerV1(entry),published=pointer.digest!==before;
 let oneMoment:boolean|null=null,versions:Record<string,number[]>|undefined;
 if(published){
  const manifest=JSON.parse(readFileSync(entry.snapshot(pointer.digest),"utf8")) as{files:{path:string;sha256:string}[]},rows=readFileSync(log,"utf8").trim().split("\n").map(line=>JSON.parse(line) as{path:string;digest:string;before:number;after:number});
  let from=0,until=Infinity;versions={};
  for(const path of FILES){
   const digest=manifest.files.find(file=>file.path===path)?.sha256,own=rows.filter(row=>row.path===path),at=own.findIndex(row=>row.digest===digest);
   if(at<0&&digest!==initial.get(path)){from=Infinity;continue;}
   from=Math.max(from,at<0?0:own[at]!.before);until=Math.min(until,own[at+1]?.after??Infinity);versions[path]=[at+1];
  }
  oneMoment=from<=until;
 }
 console.log(JSON.stringify({side:proof?"stage":"without-moment",run,exit,published,milliseconds,oneMoment,versions}));
 rmSync(root,{recursive:true,force:true});
}
rmSync(scratch,{recursive:true,force:true});
process.exit(0);
