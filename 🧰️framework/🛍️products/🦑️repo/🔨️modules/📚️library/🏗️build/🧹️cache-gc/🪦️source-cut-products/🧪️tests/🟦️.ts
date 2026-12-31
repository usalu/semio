/** 🪦️ Contract: the notice of a reclaim names its bytes in both languages and equals the Python model; a reclaim in a directory removes only dead, old cuts and never the protected current or a live one. The products of a source cut are retired only when no live snapshot carries its id, nothing wrote below it for the declared age and the live set was readable; the verdict equals the fixture and an independent Python model, and the live set is the snapshot directory listing.
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {sourceCutMaintenanceOutcomeV1,collectSourceCutProductsForArgsV1,collectSourceCutProductsForGcV1,liveSourceCutIdsV1,retireSourceCutProductsInDirectoryV1,reclaimDeadSourceCutProductsV1,reclaimSourceCutProductsV1,retiredSourceCutProductsV1,sourceCutProductsNoticeBothV1,unreceiptedProductsDirectoryV1,sourceCutProductsNoticeV1,type SourceCutProductsOutcomeV1,type SourceCutProductsReasonV1,type SourceCutProductsVerdictV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

type Case=Readonly<{name:string;facts:Readonly<{present:readonly Readonly<{name:string;ageMs:number}>[];live:readonly string[]|null}>;expected:SourceCutProductsVerdictV1}>;
type Notice=Readonly<{name:string;outcome:SourceCutProductsOutcomeV1;scope:"launch"|"admission";expected:Readonly<{en:string;de:string}>}>;
const reasons:readonly SourceCutProductsReasonV1[]=["foreign","live","live-unknown","young","deferred"];
const reasonV1=(value:string):SourceCutProductsReasonV1=>{const found=reasons.find(reason=>reason===value);if(found===undefined)throw Error("unknown reason "+value);return found;};
const cases:readonly Case[]=fixture.cases.map(row=>({name:row.name,facts:row.facts,expected:{retire:row.expected.retire,keep:Object.fromEntries(Object.entries(row.expected.keep).flatMap(([name,reason])=>typeof reason==="string"?[[name,reasonV1(reason)]]:[]))}}));
const notices=fixture.notices as readonly Notice[],policy=schema.properties.policy.properties,python=testPythonV1()??"python3";
type Selection=Readonly<{name:string;command:Readonly<{operation:string;only:readonly string[]|null;except:readonly string[]|null;language:"en"|"de"|null}>;expected:readonly ("en"|"de")[]}>;
const selections=fixture.selections as readonly Selection[];
const collected=async(command:Selection["command"],dryRun=false,fail?:string)=>{
 const asked:string[]=[],written:string[]=[];
 await collectSourceCutProductsForGcV1({operation:command.operation,dryRun,only:command.only?new Set(command.only):undefined,except:command.except?new Set(command.except):undefined,language:command.language??undefined},async(language,dry)=>{asked.push(language);if(fail)throw Error(fail);return language+" "+dry;},line=>written.push(line));
 return{asked,written};
};
const verdict=(facts:Case["facts"])=>retiredSourceCutProductsV1({present:facts.present,live:facts.live===null?null:new Set(facts.live)});

test("every fixture case has its declared verdict",()=>{for(const row of cases)expect({name:row.name,...verdict(row.facts)}).toEqual({name:row.name,...row.expected});});

test("the verdicts equal an independent Python model",()=>{
 const result=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py"),String(policy.minimumAgeMilliseconds.const),String(policy.maximumRetiredPerRun.const),String(checkoutSnapshotIdV1("0".repeat(64)).length),join(import.meta.dir,"..","🧬️schema","🔣️.json")],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(result.status).toBe(0);
 expect(JSON.parse(result.stdout)).toEqual({verdicts:cases.map(row=>({retire:[...verdict(row.facts).retire],keep:{...verdict(row.facts).keep}})),notices:notices.map(row=>({en:sourceCutProductsNoticeV1(row.outcome,row.scope,"en"),de:sourceCutProductsNoticeV1(row.outcome,row.scope,"de")})),selections:selections.map(row=>[...row.expected]),skipped:fixture.partitions.map(row=>row.skipped)});
});

test("a products partition with a backing and no receipt is skipped before the store is entered, visibly and untouched",async()=>{
 const state=mkdtempSync(join(tmpdir(),"semio-cuts-")),environment={SEMIO_LAND_CACHE:state};
 try{
  for(const[at,row]of fixture.partitions.entries()){
   const root=join(state,"w"+at),directory=join(root,".cache","b","p");
   mkdirSync(join(directory,"m"),{recursive:true});mkdirSync(checkoutSnapshotBaseV1(root,environment),{recursive:true});
   if(row.backing!==null)writeFileSync(join(directory,row.backing),"backing");
   if(row.receipt)writeFileSync(join(directory,"image.json"),"{}");
   expect(unreceiptedProductsDirectoryV1(root),row.name).toBe(row.skipped?directory:undefined);
   if(!row.skipped)continue;
   const before=readdirSync(directory).sort(),control={signal:new AbortController().signal}as never;
   expect(await reclaimDeadSourceCutProductsV1(root,false,[],control,{}as never,environment),row.name).toEqual({status:"unreceipted",count:0,bytes:0,reason:directory});
   for(const language of["en","de"]as const)expect(await reclaimSourceCutProductsV1(root,false,language,control,{}as never,environment),row.name).toBe(schema.properties.policy.properties.messages.properties.unreceipted.properties[language].const.replace("{reason}",directory));
   expect(readdirSync(directory).sort()).toEqual(before);
  }
 }finally{rmSync(state,{recursive:true,force:true});}
});

test("the live set is the listing of the snapshot directory and unknown without it",()=>{
 const state=mkdtempSync(join(tmpdir(),"semio-cuts-")),environment={SEMIO_LAND_CACHE:state},workspace=join(state,"workspace");
 try{
  expect(liveSourceCutIdsV1(workspace,environment)).toBeNull();
  const base=checkoutSnapshotBaseV1(workspace,environment);
  mkdirSync(join(base,"0123456789ab"),{recursive:true});mkdirSync(join(base,".holders"));mkdirSync(join(base,".t1-abcd"));writeFileSync(join(base,"stray"),"");
  expect([...liveSourceCutIdsV1(workspace,environment)!]).toEqual(["0123456789ab"]);
 }finally{rmSync(state,{recursive:true,force:true});}
});

test("every notice fixture is reported in both languages and silent when nothing was reclaimed",()=>{
 for(const row of notices){
  expect({name:row.name,en:sourceCutProductsNoticeV1(row.outcome,row.scope,"en"),de:sourceCutProductsNoticeV1(row.outcome,row.scope,"de")}).toEqual({name:row.name,...row.expected});
  expect(sourceCutProductsNoticeBothV1(row.outcome,row.scope)).toBe([row.expected.en,row.expected.de].filter(Boolean).join("\n"));
 }
});

test("a reclaim in the products directory removes dead old cuts, keeps the protected and live ones and counts the bytes",async()=>{
 const state=mkdtempSync(join(tmpdir(),"semio-cut-products-")),base=join(state,"c"),digest=(id:string)=>id.padEnd(64,"0"),old=new Date(Date.now()-86_400_000);
 try{
  const dead=digest("dead"),current=digest("cafe00000001"),live=digest("beef00000002"),young=digest("aaaa00000003");
  for(const name of[dead,current,live,young]){mkdirSync(join(base,name,"browser"),{recursive:true});writeFileSync(join(base,name,"browser","a.bin"),Buffer.alloc(1000));}
  mkdirSync(join(base,"scratch"));
  for(const name of[dead,current,live])utimesSync(join(base,name),old,old);
  const ids=new Set([checkoutSnapshotIdV1(current),checkoutSnapshotIdV1(live)]);
  const dry=await retireSourceCutProductsInDirectoryV1(base,ids,true);
  expect(dry).toEqual({status:"wouldRetire",count:1,bytes:0});expect(existsSync(join(base,dead))).toBe(true);
  const done=await retireSourceCutProductsInDirectoryV1(base,ids,false);
  expect(done).toEqual({status:"retired",count:1,bytes:1000});
  expect([dead,current,live,young].map(name=>existsSync(join(base,name)))).toEqual([false,true,true,true]);
  expect(existsSync(join(base,"scratch"))).toBe(true);
  expect(await retireSourceCutProductsInDirectoryV1(base,ids,false)).toEqual({status:"none",count:0,bytes:0});
  expect(await retireSourceCutProductsInDirectoryV1(join(state,"absent"),ids,false)).toEqual({status:"none",count:0,bytes:0});
 }finally{rmSync(state,{recursive:true,force:true});}
});

test("the collector retires them for the declared selections, once per language it reports in",async()=>{
 for(const row of selections){const run=await collected(row.command);expect({name:row.name,asked:run.asked}).toEqual({name:row.name,asked:[...row.expected]});}
 expect((await collected(selections[0]!.command,true)).written).toEqual(["en true","de true"]);
});

test("a retirement that fails is a line of the collection, never its end",async()=>{
 const run=await collected(selections[1]!.command,false,"EACCES\nstack");
 expect(run.written).toEqual(["Produkte toter Quellschnitte konnten nicht freigegeben werden: EACCES."]);
});

test("CAS status and a dry-run collection skip the ledger parser and retirement",async()=>{
 const unexpected=()=>{throw Error("CAS must skip the ledger postphase");};
 for(const args of [["cas","status"],["cas","gc","--unreferenced","--dry-run"]]){
  await collectSourceCutProductsForArgsV1(args,unexpected,unexpected,unexpected);
 }
});

test("the collector command calls the retirement",()=>{
 const command=readFileSync(join(import.meta.dir,"..","..","⌨️command","🟦️.ts"),"utf8");
 expect(command).toMatch(/collectSourceCutProductsForArgsV1\(args,cacheArgumentsV1,\(language,dryRun\)=>reclaimSourceCutProductsV1\(root,dryRun,language,phaseControl,invocation\)/u);
});

test("nonwaiting maintenance preserves an acquired outcome and reports a busy image",()=>{
 const result={status:"retired",count:2,bytes:1024} as const;
 expect(sourceCutMaintenanceOutcomeV1({acquired:true,value:result})).toBe(result);
 expect(sourceCutMaintenanceOutcomeV1({acquired:false})).toEqual({status:"busy",count:0,bytes:0});
});
