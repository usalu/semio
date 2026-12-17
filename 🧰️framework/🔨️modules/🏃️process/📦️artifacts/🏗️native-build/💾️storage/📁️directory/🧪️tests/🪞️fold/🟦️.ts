/** 🪞️ Tests for storage directory fold. */
import{test,expect}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync}from"node:fs";
import{join,resolve}from"node:path";
import{testScratchRootV1}from"../../../../../../🧪️testing/🏖️sandbox/🟦️.ts";
import{allocateNativeDirectoryV1,nativeDirectoryCaseModeV1,nativeDirectoryFoldCollisionsV1,nativeDirectoryProtocolV1,readNativeDirectoryAnchorFileV1,type NativeDirectoryPlatformPortV1}from"../../🟦️.ts";
import{requireNativeDirectoryFoldFreeNamesV1,scanNativeDirectoryFoldCollisionsV1}from"../../🪞️fold/🟦️.ts";
import{directoryPartitionStorageOperationsV1}from"../../../🔌️backends/📁️directory-partition/🟦️.ts";
import fixture from"./🧫️fixtures/🔣️.json";
const protocol=nativeDirectoryProtocolV1(),scratch=()=>realpathSync(mkdtempSync(join(testScratchRootV1("fold"),"fold-")));
const port=(kind:"exchange"|"journaled",prepare:()=>void):NativeDirectoryPlatformPortV1=>({kind,swap:()=>{},flush:()=>{},pending:()=>false,recover:()=>"clean",prepareVolume:prepare});
const place=(base:string,name:string)=>{const directory=join(base,name);mkdirSync(join(directory,protocol.root),{recursive:true});return directory;};
const envelope={filesystemBytes:33554432,maximumPhysicalBytes:33554432};
test("a Windows host without per-directory case sensitivity declares the partition fold-safe, any other refusal still stops the allocation",()=>{
 const base=scratch();try{
  for(const key of protocol.foldSafeRefusals){
   const directory=place(base,key);allocateNativeDirectoryV1({directory,...envelope},()=>false,port("journaled",()=>{throw Error((protocol.refusals as Record<string,string>)[key]);}));
   expect(nativeDirectoryCaseModeV1(directory)).toBe("fold-safe");expect(readNativeDirectoryAnchorFileV1(directory).caseFold).toBe("insensitive");
  }
  for(const key of["caseNotEmpty","caseUnverified"]){
   const directory=place(base,key);expect(()=>allocateNativeDirectoryV1({directory,...envelope},()=>false,port("journaled",()=>{throw Error((protocol.refusals as Record<string,string>)[key]);}))).toThrow();
   expect(existsSync(join(directory,protocol.volume)),key).toBe(false);expect(existsSync(join(directory,protocol.anchor)),key).toBe(false);
  }
  const sensitive=place(base,"sensitive");allocateNativeDirectoryV1({directory:sensitive,...envelope},()=>true,port("journaled",()=>{}));expect(nativeDirectoryCaseModeV1(sensitive)).toBe("sensitive");expect(readNativeDirectoryAnchorFileV1(sensitive).caseFold).toBeUndefined();
 }finally{rmSync(base,{recursive:true,force:true});}
});
const oracle=()=>{const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),resolve(import.meta.dir,"🧫️fixtures/🔣️.json"),resolve(import.meta.dir,"../../🧬️schema/🔣️.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout)as Record<"census"|"allocation"|"tree"|"names",Record<string,unknown>>;};
const virtual=(entries:readonly string[])=>{const children=new Map<string,{name:string;directory:boolean}[]>([["/virtual",[]]]);for(const entry of entries){const parts=entry.replace(/\/$/u,"").split("/"),parent="/virtual"+(parts.length>1?"/"+parts.slice(0,-1).join("/"):"");children.get(parent)!.push({name:parts.at(-1)!,directory:entry.endsWith("/")});if(entry.endsWith("/"))children.set("/virtual/"+parts.join("/"),[]);}return async(path:string)=>children.get(path)??[];};
test("the collision census equals the independent oracle on every language-agnostic row, case, normalization and script case included",()=>{
 const answers=oracle();
 for(const row of fixture.census){expect(nativeDirectoryFoldCollisionsV1(row.names),row.id).toEqual(row.groups);expect(answers.census[row.id],row.id+" (oracle)").toEqual(row.groups);}
});
test("a partition allocates fold-safe only where its exchange host folds case, and refuses everywhere else",()=>{
 const answers=oracle(),base=scratch();try{
  for(const row of fixture.allocation){
   const directory=place(base,row.id);let actual:string;
   try{allocateNativeDirectoryV1({directory,...envelope},()=>row.sensitive,port(row.kind as "exchange"|"journaled",()=>{}));actual=nativeDirectoryCaseModeV1(directory);}catch{actual="refused";}
   expect(actual,row.id).toBe(row.expect);expect(answers.allocation[row.id],row.id+" (oracle)").toBe(row.expect);
   if(row.expect==="refused"){expect(existsSync(join(directory,protocol.volume)),row.id).toBe(false);expect(existsSync(join(directory,protocol.anchor)),row.id).toBe(false);}
  }
 }finally{rmSync(base,{recursive:true,force:true});}
});
test("the fold guard refuses merging names in a fold-safe partition tree and plan, and its collisions equal the oracle",async()=>{
 const answers=oracle();
 for(const row of fixture.tree){const found=await scanNativeDirectoryFoldCollisionsV1("/virtual",{list:virtual(row.entries)});expect(found,row.id).toEqual(row.collisions);expect(answers.tree[row.id],row.id+" (oracle)").toEqual(row.collisions);}
 const base=scratch();try{
  for(const row of fixture.names){
   const directory=place(base,row.id);allocateNativeDirectoryV1({directory,...envelope},()=>row.mode==="sensitive",port("exchange",()=>{}));
   let admitted=true,message="";try{if(nativeDirectoryCaseModeV1(directory)==="fold-safe")requireNativeDirectoryFoldFreeNamesV1(directory,row.names);}catch(error){admitted=false;message=(error as Error).message;}
   expect(admitted,row.id).toBe(row.admitted);expect(answers.names[row.id],row.id+" (oracle)").toBe(row.admitted);
   if(!admitted)expect(message.startsWith(fixture.refusalText.foldCollision.en.split("{")[0]!),message).toBe(true);
  }
 }finally{rmSync(base,{recursive:true,force:true});}
 expect(protocol.foldGuard.texts).toEqual(fixture.refusalText.foldCollision);
});

test("publication measures a fold-safe partition and respects cancellation",async()=>{
 const base=scratch();try{const directory=place(base,"publication");allocateNativeDirectoryV1({directory,...envelope},()=>false,port("exchange",()=>{}),"darwin");const root=join(directory,protocol.root);expect(await directoryPartitionStorageOperationsV1.publication.freshUsedBytes(root,envelope.maximumPhysicalBytes)).toBeGreaterThanOrEqual(0);const controller=new AbortController();controller.abort();await expect(directoryPartitionStorageOperationsV1.publication.freshUsedBytes(root,envelope.maximumPhysicalBytes,controller.signal)).rejects.toThrow();}finally{rmSync(base,{recursive:true,force:true});}
});
