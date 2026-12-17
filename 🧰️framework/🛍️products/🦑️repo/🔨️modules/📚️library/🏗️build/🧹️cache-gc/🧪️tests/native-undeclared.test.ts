import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {cacheRunnerPortsV1,cacheSnapshotHolderV1,collectCacheV1,nativeUndeclaredHolderV1,removeCacheTreeV1} from "../🏃️runner/🟦️.ts";
import {readCacheLedgerV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import fixture from "./native-undeclared.json" with {type:"json"};
import {runToolSyncV1} from "../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";

test("undeclared collection preserves native image owners and collects ordinary entries",async()=>{
 const root=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!root)throw Error("Native undeclared fixture directory required");mkdirSync(root,{recursive:true});
 const workspace=mkdtempSync(join(root,"native-gc-")),base=join(workspace,".cache","b"),time=Date.now()+30*86400000;
 const purpose={en:"fixture",de:"fixture"},partitions={nx:{directory:".cache/b/n",capacityBytes:1073741824,maximumLogicalBytes:1073741824}};
 const ledger=readCacheLedgerV1({version:1,roots:{repository:{directory:"r/cache",maximumBytes:1073741824,undeclaredUnusedAgeMs:1,undeclaredQuietMs:0,ignored:[]},native:{directory:".cache",maximumBytes:1073741824,undeclaredUnusedAgeMs:1,undeclaredQuietMs:0,ignored:[]},rust:{directory:".r",maximumBytes:0,undeclaredUnusedAgeMs:1,undeclaredQuietMs:0,ignored:[]}},areas:[{id:"nx",root:"native",kind:"partition",directory:"b/n",partition:"nx",managed:{owner:"image"},recreate:"derived",writers:["w"],purpose}],retirements:[]},partitions);
 const claims:string[]=[];
 try{
  for(const [name,letter] of [["mounted","a"],["detached","b"]] as const){
   const directory=join(base,name),allocation=letter.repeat(32),identity={dev:"1",ino:"2",mode:16832},request={version:1,allocation,parentIdentity:"parent",directory,filesystemBytes:166723584,maximumPhysicalBytes:167772160,policySha256:"c".repeat(64)};
   mkdirSync(join(directory,"m"),{recursive:true});writeFileSync(join(directory,"fixed.dmg"),"image");writeFileSync(join(directory,"image.json"),"{}");
   const claim=join(base,".native-birth-"+allocation+".jsonl");claims.push(claim);writeFileSync(claim,[{version:1,request,stage:"declared",parent:identity,directory:null,root:null},{version:1,request,stage:"directory",parent:identity,directory:identity,root:null},{version:1,request,stage:"root",parent:identity,directory:identity,root:identity}].map(JSON.stringify).join("\n")+"\n");
  }
  mkdirSync(join(base,"ordinary-sibling","sub"),{recursive:true});writeFileSync(join(base,"ordinary-sibling","sub","file"),"x");
  mkdirSync(join(workspace,".cache","nested","child"),{recursive:true});writeFileSync(join(workspace,".cache","nested","child","fixed.dmg"),"image");writeFileSync(join(workspace,".cache","nested","child","image.json"),"{}");
  mkdirSync(join(workspace,".cache","ordinary"),{recursive:true});writeFileSync(join(workspace,".cache","ordinary","image.json"),"ordinary");
  const busy=join(workspace,".cache","busy");mkdirSync(busy);writeFileSync(join(busy,"file"),"x");
  const racing=join(workspace,".cache","racing");mkdirSync(racing);writeFileSync(join(racing,"file"),"x");let injected=false;
  const late=join(workspace,".cache","late");mkdirSync(join(late,"child"),{recursive:true});writeFileSync(join(late,"child","file"),"x");let lateInjected=false;const released:string[]=[];
  const ports=cacheRunnerPortsV1({signal:new AbortController().signal,now:()=>time,progress:async stage=>{if(stage==="remove:native:undeclared/late"&&!lateInjected){lateInjected=true;writeFileSync(join(late,".native-birth-"+"e".repeat(32)+".jsonl"),"{\n");}},exclusive:async resource=>{if(resource==="native-fixed-image:"+busy)return undefined;if(resource==="native-fixed-image:"+racing&&!injected){injected=true;const allocation="d".repeat(32),identity={dev:"1",ino:"2",mode:16832},request={version:1,allocation,parentIdentity:"parent",directory:racing,filesystemBytes:166723584,maximumPhysicalBytes:167772160,policySha256:"c".repeat(64)};writeFileSync(join(workspace,".cache",".native-birth-"+allocation+".jsonl"),[{version:1,request,stage:"declared",parent:identity,directory:null,root:null},{version:1,request,stage:"directory",parent:identity,directory:identity,root:null},{version:1,request,stage:"root",parent:identity,directory:identity,root:identity}].map(JSON.stringify).join("\n")+"\n");}return{release:()=>{released.push(resource);}};},alive:()=>false,sqliteFree:async()=>true,mountPoints:async()=>[join(base,"mounted","m")]});
  await collectCacheV1(workspace,ledger,{dryRun:false,only:new Set(["undeclared"]),reclaimBytes:1073741824},ports,{language:"en",write:()=>{}},partitions);
  const actual={mounted:existsSync(join(base,"mounted"))?"kept":"removed",detached:existsSync(join(base,"detached"))?"kept":"removed",sidecars:claims.every(existsSync)?"kept":"removed",nested:existsSync(join(workspace,".cache","nested"))?"kept":"removed",racing:existsSync(racing)?"kept":"removed",late:existsSync(join(late,"child"))?"kept":"removed",busy:existsSync(busy)?"kept":"removed",ordinary:existsSync(join(workspace,".cache","ordinary"))?"kept":"removed",sibling:existsSync(join(base,"ordinary-sibling"))?"kept":"removed"};
  expect(injected).toBe(true);expect(lateInjected).toBe(true);expect(released).toContain("native-fixed-image:"+late);expect(released).toContain("native-fixed-image:"+join(base,"ordinary-sibling","sub"));
  expect(actual).toEqual(fixture.expected);
  const oracle=runToolSyncV1("python",["-I",join(import.meta.dir,"native-undeclared-oracle.py"),JSON.stringify(fixture.roles)],{encoding:"utf8",caller:import.meta.url,timeout:10000});expect(oracle.status).toBe(0);expect(actual).toEqual(JSON.parse(oracle.stdout.toString()));
 }finally{rmSync(workspace,{recursive:true,force:true});}
});

test("an incomplete canonical creator claim keeps its sibling namespace",async()=>{
 const root=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!root)throw Error("Native undeclared fixture directory required");mkdirSync(root,{recursive:true});const directory=mkdtempSync(join(root,"native-claim-")),claim=join(directory,".native-birth-"+"a".repeat(32)+".jsonl");
 try{writeFileSync(claim,"{\n");expect(await nativeUndeclaredHolderV1(claim)).toBe("native-creator-claim");expect(await nativeUndeclaredHolderV1(join(directory,"sibling"))).toBe("native-claims-unreadable");}
 finally{rmSync(directory,{recursive:true,force:true});}
});

test("an unavailable mount census refuses a generic mount guard",async()=>{
 expect(await cacheSnapshotHolderV1("/unobserved",{alive:()=>false,mountPoints:async()=>{throw Error("unavailable");}},false)).toBe("mount:unavailable");
});

test("guarded traversal samples mounts once and refuses a child replaced by a symlink",async()=>{
 if(process.platform==="win32")return;
 const root=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!root)throw Error("Native undeclared fixture directory required");mkdirSync(root,{recursive:true});const directory=mkdtempSync(join(root,"native-walk-")),unit=join(directory,"unit"),child=join(unit,"child"),outside=join(directory,"outside");
 mkdirSync(child,{recursive:true});mkdirSync(outside);writeFileSync(join(child,"local"),"x");writeFileSync(join(outside,"sentinel"),"x");let calls=0,swapped=false;
 const ports=cacheRunnerPortsV1({signal:new AbortController().signal,now:Date.now,progress:async()=>{},mountPoints:async()=>{calls++;return[];},exclusive:async resource=>{if(resource==="native-fixed-image:"+child&&!swapped){swapped=true;rmSync(child,{recursive:true});symlinkSync(outside,child);}return{release:()=>{}};}});
 try{await expect(removeCacheTreeV1(unit,ports,"fixture",true)).rejects.toThrow();expect(swapped).toBe(true);expect(existsSync(join(outside,"sentinel"))).toBe(true);expect(calls).toBe(1);}
 finally{rmSync(directory,{recursive:true,force:true});}
});
