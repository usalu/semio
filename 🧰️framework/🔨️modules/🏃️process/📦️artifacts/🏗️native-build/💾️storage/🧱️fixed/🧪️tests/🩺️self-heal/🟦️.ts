import{test,expect}from"bun:test";
import Ajv from"ajv";
import{Database}from"bun:sqlite";
import{mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import corpus from"./🔣️.json";
import schema from"../../🧬️schema/🔣️.json";
import{allocateNativeDirectoryV1,nativeDirectoryPlaceholderLostV1}from"../../../📁️directory/🟦️.ts";
import{decideNativeFixedPartitionV1,nativeFixedHoldsRuntimeV1,nativeFixedPartitionVerdictV1,observeNativeFixedPartitionFactsV1}from"../../🌱️birth/🟦️.ts";

test("partition verdict vectors match the schema, an independent SQL oracle and the implementation",()=>{
 const validate=new Ajv({strict:true}).compile(schema.definitions.PartitionHealCase),db=new Database(":memory:"),oracle=db.query(`SELECT CASE WHEN ?4='other' AND ?6 THEN 'refuse-mounted' WHEN ?7 OR ?2='other' OR (?2<>'absent' AND (?1='other' OR ?4='other')) THEN 'refuse-protected' WHEN ?4='other' THEN 'retain-mounted' WHEN ?1='file' THEN CASE WHEN ?8='lost' THEN 'rebirth' ELSE 'open' END ELSE 'rebirth' END AS verdict`);
 try{for(const row of corpus.cases){expect(validate(row)).toBe(true);expect((oracle.get(row.anchor,row.receipt,row.root,row.rootDevice,JSON.stringify(row.entries),row.holdsRuntime?1:0,row.alternate?1:0,row.placeholder)as{verdict:string}).verdict).toBe(row.verdict);expect(decideNativeFixedPartitionV1(row as never)).toBe(row.verdict);}}finally{db.close();}
 expect(new Set(corpus.cases.map(row=>row.verdict))).toEqual(new Set(["open","rebirth","retain-mounted","refuse-mounted","refuse-protected"]));
});

test("physical partition states observe into the verdict without following links",()=>{
 const parent=mkdtempSync(join(tmpdir(),"semio-heal-")),at=(name:string)=>{const directory=join(parent,name);mkdirSync(directory);return{directory,anchor:join(directory,"fixed.dir"),receipt:join(directory,"image.json"),root:join(directory,"m")};};
 try{
  const current=at("current");writeFileSync(current.anchor,"a");writeFileSync(current.receipt,"{}");mkdirSync(current.root);
  const foreign=at("foreign");writeFileSync(join(foreign.directory,"foreign.bin"),"x");writeFileSync(foreign.receipt,"{}");mkdirSync(foreign.root);
  const alternate=at("alternate");writeFileSync(join(alternate.directory,"fixed.dmg"),"x");mkdirSync(alternate.root);
  const changed=at("changed");mkdirSync(changed.root);
  const bare=at("bare");mkdirSync(bare.root);
  const linked=at("linked");symlinkSync(parent,linked.root);
  const shell=at("shell");
  const verdict=(row:ReturnType<typeof at>)=>nativeFixedPartitionVerdictV1(row.directory,row.anchor,row.receipt,row.root);
  expect(verdict(changed)).toBe("rebirth");writeFileSync(changed.receipt,"{}");expect(verdict(changed)).toBe("rebirth");
  expect(verdict(current)).toBe("open");expect(verdict(foreign)).toBe("rebirth");expect(()=>verdict(alternate)).toThrow("published-fixed-backing-requires-its-original-backend");expect(verdict(bare)).toBe("rebirth");expect(verdict(linked)).toBe("rebirth");expect(verdict(shell)).toBe("rebirth");
  expect(observeNativeFixedPartitionFactsV1(foreign.directory,foreign.anchor,foreign.receipt,foreign.root)).toEqual({anchor:"absent",receipt:"file",root:"directory",rootDevice:"same",placeholder:"original",holdsRuntime:false,alternate:false,entries:["foreign.bin","image.json","m"]});
 }finally{rmSync(parent,{recursive:true,force:true});}
});

test("the partition that holds the runtime of the launcher is found by real path, never by name",()=>{
 const parent=mkdtempSync(join(tmpdir(),"semio-heal-")),inside=join(parent,"t","m","bun","h"),outside=join(parent,"u");
 try{
  mkdirSync(inside,{recursive:true});mkdirSync(outside);writeFileSync(join(inside,"bun"),"x");symlinkSync(join(parent,"t"),join(parent,"alias"));
  expect(nativeFixedHoldsRuntimeV1(join(parent,"t"),{},join(inside,"bun"))).toBe(true);
  expect(nativeFixedHoldsRuntimeV1(join(parent,"alias"),{},join(inside,"bun"))).toBe(true);
  expect(nativeFixedHoldsRuntimeV1(join(parent,"t"),{SEMIO_RUNTIME_CACHE:join(parent,"t","m","bun")},join(outside,"none"))).toBe(true);
  expect(nativeFixedHoldsRuntimeV1(outside,{SEMIO_RUNTIME_CACHE:join(parent,"t","m","bun")},join(inside,"bun"))).toBe(false);
  expect(nativeFixedHoldsRuntimeV1(join(parent,"t"),{},join(outside,"none"))).toBe(false);
 }finally{rmSync(parent,{recursive:true,force:true});}
});

test("a directory partition whose placeholder was replaced is reborn, an intact one opens",()=>{
 const parent=mkdtempSync(join(tmpdir(),"semio-heal-")),directory=join(parent,"p");
 try{
  mkdirSync(directory);mkdirSync(join(directory,"m"));
  allocateNativeDirectoryV1({directory,filesystemBytes:1<<26,maximumPhysicalBytes:1<<26});
  const verdict=()=>nativeFixedPartitionVerdictV1(directory,join(directory,"fixed.dir"),join(directory,"image.json"),join(directory,"m"));
  expect(verdict()).toBe("open");expect(nativeDirectoryPlaceholderLostV1(directory)).toBe(false);
  rmSync(join(directory,"m"),{recursive:true});mkdirSync(join(directory,"m"));
  expect(nativeDirectoryPlaceholderLostV1(directory)).toBe(true);expect(verdict()).toBe("rebirth");
  writeFileSync(join(directory,"image.json"),"{}");expect(verdict()).toBe("rebirth");
 }finally{rmSync(parent,{recursive:true,force:true});}
});
