import{expect,test}from"bun:test";
import{existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,renameSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{nativeCreatorClaimVerdictV1,quarantineSupersededNativeCreatorClaimV1,SUPERSEDED_CLAIM_PROTOCOL_V1 as P}from"../🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};

const allocation="0123456789abcdef0123456789abcdef",policy="a".repeat(64);
const identity=(path:string)=>{const row=lstatSync(path,{bigint:true});return{dev:String(row.dev),ino:String(row.ino),mode:Number(row.mode)};};
const receipt=(directory:string,mount:string)=>writeFileSync(join(directory,"image.json"),JSON.stringify({version:1,mountDirectory:identity(mount)}));

function birth(){
 const root=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"superseded-"))),parent=join(root,"b"),directory=join(parent,"n-1"),mount=join(directory,"m");
 mkdirSync(mount,{recursive:true});
 const parentStat=lstatSync(parent,{bigint:true}),request={version:1,allocation,parentIdentity:JSON.stringify([Number(parentStat.dev),Number(parentStat.ino),1609605120,16777251]),directory,filesystemBytes:166723584,maximumPhysicalBytes:167772160,policySha256:policy};
 const at=(stage:string,directoryIdentity:unknown,rootIdentity:unknown)=>JSON.stringify({version:1,request,stage,parent:identity(parent),directory:directoryIdentity,root:rootIdentity});
 const lines=[at("declared",null,null),at("directory",identity(directory),null),at("root",identity(directory),identity(mount))];
 const sidecar=join(parent,P.filename+allocation+P.suffix);writeFileSync(sidecar,lines.join("\n")+"\n");
 return{root,parent,directory,mount,request,sidecar};
}
const replace=(birthed:ReturnType<typeof birth>,proof:boolean)=>{
 const aside=birthed.directory+".old";
 renameSync(birthed.directory,aside);mkdirSync(birthed.mount,{recursive:true});rmSync(aside,{recursive:true});
 if(proof)receipt(birthed.directory,birthed.mount);
};

/** Contract: a claim whose directory and underlying root are the live ones is current; a replaced directory whose live receipt names another underlying root is superseded and only its sidecar is quarantined with a note; a replaced directory without that proof stays unproven and refuses. */
test("a current claim is current, a replaced directory with another owner's receipt is superseded and quarantined, one without proof is refused",async()=>{
 const current=birth();
 try{
  expect((await nativeCreatorClaimVerdictV1(current.request as never)).verdict).toBe("current");
 }finally{rmSync(current.root,{recursive:true,force:true});}

 const stale=birth();
 try{
  replace(stale,true);
  const verdict=await nativeCreatorClaimVerdictV1(stale.request as never);
  expect(verdict.verdict).toBe("superseded");
  const authorized:string[]=[];
  const outcome=await quarantineSupersededNativeCreatorClaimV1({request:stale.request as never,verdict,authorize:()=>{authorized.push("x");},now:()=>1234});
  expect(authorized.length).toBeGreaterThan(0);
  expect(existsSync(stale.sidecar)).toBe(false);
  const folder=join(stale.parent,P.quarantineDirectory);
  expect(outcome.quarantine).toBe(join(folder,allocation+P.suffix));
  expect(readdirSync(folder).sort()).toEqual([allocation+P.suffix,allocation+P.noteSuffix]);
  const note=JSON.parse(readFileSync(join(folder,allocation+P.noteSuffix),"utf8"));
  expect(validateJsonSchemaSubset(schema.definitions.Note,note,schema)).toEqual([]);
  expect(note.textKey).toBe(P.textKeys.stale);expect(note.quarantinedMs).toBe(1234);
  const python=Bun.spawnSync(["python3","-I","-c","import json,sys;n=json.load(open(sys.argv[1]));print(n['allocation'],n['verdict'],n['reason'])",join(folder,allocation+P.noteSuffix)]);
  expect(python.stdout.toString().trim()).toBe(allocation+" superseded replaced");
  expect(existsSync(join(stale.directory,"image.json"))).toBe(true);expect(existsSync(stale.mount)).toBe(true);
 }finally{rmSync(stale.root,{recursive:true,force:true});}

 const unproven=birth();
 try{
  replace(unproven,false);
  const verdict=await nativeCreatorClaimVerdictV1(unproven.request as never);
  expect(verdict.verdict).toBe("unproven");
  await expect(quarantineSupersededNativeCreatorClaimV1({request:unproven.request as never,verdict,authorize:()=>undefined})).rejects.toThrow();
  expect(existsSync(unproven.sidecar)).toBe(true);expect(existsSync(join(unproven.parent,P.quarantineDirectory))).toBe(false);
 }finally{rmSync(unproven.root,{recursive:true,force:true});}
});

/** Contract: a superseded child is released only when every obligation holds, and evidence of a physical removal is not part of its closed shape. */
test("the superseded child retirement decision needs every obligation and refuses a physical removal claim",async()=>{
 const{nativeSupersededChildRetirementDecisionV1}=await import("../../../🧹️cleanup/📋️state/🟦️.ts");
 const done={version:1,known:true,committed:true,parentRetained:true,childForeign:true,claimQuarantined:true,readersClosed:true,requestBound:true,metadataSynced:true,kernelClosed:true,phase:"cleanup"};
 expect(nativeSupersededChildRetirementDecisionV1(done)).toBe(true);
 expect(nativeSupersededChildRetirementDecisionV1({...done,claimQuarantined:false})).toBe(false);
 expect(nativeSupersededChildRetirementDecisionV1({...done,childForeign:false})).toBe(false);
 expect(nativeSupersededChildRetirementDecisionV1({...done,phase:"body"})).toBe(false);
 expect(()=>nativeSupersededChildRetirementDecisionV1({...done,physicalRemoved:true})).toThrow();
});
