/** 🪞️ Tests for storage directory fold. */
import{test,expect}from"bun:test";
import{existsSync,mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{testScratchRootV1}from"../../../../../../🧪️testing/🏖️sandbox/🟦️.ts";
import{allocateNativeDirectoryV1,nativeDirectoryCaseModeV1,nativeDirectoryFoldCollisionsV1,nativeDirectoryProtocolV1,readNativeDirectoryAnchorFileV1,type NativeDirectoryPlatformPortV1}from"../../🟦️.ts";
import{requireNativeDirectoryFoldFreeNamesV1}from"../../🪞️fold/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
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
  const posix=place(base,"posix");allocateNativeDirectoryV1({directory:posix,...envelope},()=>false,port("exchange",()=>{}));expect(nativeDirectoryCaseModeV1(posix)).toBe("fold-safe");
  const sensitive=place(base,"sensitive");allocateNativeDirectoryV1({directory:sensitive,...envelope},()=>true,port("journaled",()=>{}));expect(nativeDirectoryCaseModeV1(sensitive)).toBe("sensitive");expect(readNativeDirectoryAnchorFileV1(sensitive).caseFold).toBeUndefined();
 }finally{rmSync(base,{recursive:true,force:true});}
});
test("the collision census groups names that differ by case, normalization or script case, and leaves distinct names alone",()=>{
 for(const row of fixture.census){expect(nativeDirectoryFoldCollisionsV1(row.names),row.id).toEqual(row.groups);const guard=()=>requireNativeDirectoryFoldFreeNamesV1("/virtual",row.names);if(row.groups.length)expect(guard,row.id).toThrow("Fold collision in /virtual");else expect(guard,row.id).not.toThrow();}
});
test.skipIf(process.platform!=="darwin")("the directory census flags exclusive-create aliases on the Darwin host filesystem",()=>{
 const base=scratch();
 try{
  for(const row of fixture.census){const directory=join(base,row.id);mkdirSync(directory);const aliases:string[]=[];
   for(const name of row.names)try{writeFileSync(join(directory,name),name,{flag:"wx"});}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;aliases.push(name);}
   expect(readdirSync(directory).length+aliases.length,row.id).toBe(row.names.length);
   const groups=nativeDirectoryFoldCollisionsV1(row.names);for(const alias of aliases)expect(groups.some(group=>group.includes(alias)),alias).toBe(true);
  }
 }finally{rmSync(base,{recursive:true,force:true});}
});
