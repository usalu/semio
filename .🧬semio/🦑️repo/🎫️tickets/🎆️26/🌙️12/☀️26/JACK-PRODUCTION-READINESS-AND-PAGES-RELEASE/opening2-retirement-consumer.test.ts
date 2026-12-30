import {test,expect} from "bun:test";
import {join} from "node:path";
import {verifyOpeningRetirement2LandingV1} from "./opening2-retirement-consumer";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./opening-consumer.cases.json";
import schema from "./opening-consumer.schema.json";
import pins from "./opening2-retirement-pins.json";
import {evaluateOpeningRetirement2V1,opening2BatchCommandV1,opening2ProducerCommandV1} from "./opening2-retirement-consumer-core";
const ids={o12:"20000101T000000000Z-1-aaaaaa",core:"20000101T000000001Z-2-bbbbbb",batch:"20000101T000000002Z-3-cccccc",producer:"20000101T000000003Z-4-dddddd"};
const dig=(x:string)=>x.repeat(64),stage=pins.stageSha256;
const receipt={schema:"semio.jack.opening-retirement-landing/v2",coreRun:ids.core,o12Run:ids.o12,batchRun:ids.batch,stageSha256:stage,beforeSnapshotDigest:dig("a"),afterSnapshotDigest:dig("b")};
const entries=pins.entries.map(x=>({path:x.path,op:"write",base:x.base,after:x.after,area:"other"}));
const report=()=>JSON.stringify({version:1,status:"landed",landed:[pins.stage],left:[],results:[{id:pins.stage,status:"landed",mode:"land",landings:true,rollback:"rollback-proof",entries,unpublished:[]}]},null,2);
const line=(x:any)=>"[jack-opening-retirement2-landing] "+JSON.stringify(x);
test("neutral consumer fixture validates",()=>expect(new Ajv({strict:false}).validate(schema,cases)).toBe(true));
for(const c of cases)test(c.name,async()=>{
 const ticket="ticket",records:any={
 [ids.batch]:{id:ids.batch,command:opening2BatchCommandV1(ticket),state:"finished",exitCode:0,startedAtMs:5,finishedAtMs:6},
 [ids.producer]:{id:ids.producer,command:opening2ProducerCommandV1(ticket,ids.core,ids.o12),state:"finished",exitCode:0,startedAtMs:4,finishedAtMs:7}};
 const logs:any={[ids.batch]:report(),[ids.producer]:line(receipt)};
 const before=pins.entries.filter(x=>x.base!==null).map(x=>({path:x.path,sha:x.base!})),after=pins.entries.map(x=>({path:x.path,sha:x.after}));
 before.push({path:"untouched",sha:dig("d")});after.push({path:"untouched",sha:dig("d")});
 const maps:any={[dig("a")]:new Map(before.map(x=>[x.path,x.sha])),[dig("b")]:new Map(after.map(x=>[x.path,x.sha])),[dig("c")]:new Map(after.map(x=>[x.path,x.sha]))};
 let stageHash=stage,stageCalls=0,held=0,coreCalls=0;const descriptor=c.mode==="sameDescriptor"?dig("b"):dig("c");
 const core={value:{receipt:{afterSnapshotDigest:dig("e"),priorRun:ids.o12},descriptorDigest:dig("e")},record:{id:ids.core,state:"finished",exitCode:0,startedAtMs:2,finishedAtMs:3}};
 switch(c.mode){
 case "coreSplit":core.value.descriptorDigest=dig("f");break;
 case "batchFailed":records[ids.batch].exitCode=1;break;
 case "wrongCommand":records[ids.batch].command=records[ids.batch].command.replace(new RegExp(pins.stage+"$","u"),"q3");break;
 case "noMarker":logs[ids.producer]="";break;
 case "duplicateMarker":logs[ids.producer]+="\n"+line(receipt);break;
 case "wrongCore":logs[ids.producer]=line({...receipt,coreRun:ids.o12});break;
 case "wrongO1":logs[ids.producer]=line({...receipt,o12Run:ids.core});break;
 case "unpublished":{const r=JSON.parse(logs[ids.batch]);r.results[0].unpublished=["x"];logs[ids.batch]=JSON.stringify(r,null,2);break}
 case "wrongEntry":{const r=JSON.parse(logs[ids.batch]);r.results[0].entries[0].after=dig("f");logs[ids.batch]=JSON.stringify(r,null,2);break}
 case "postDrift":maps[dig("b")].delete(after[0].path);break;
 case "descriptorDrift":maps[descriptor].set(after[0].path,dig("f"));break;
 case "stageDrift":stageHash=dig("f");break;
 case "wrongOrder":records[ids.batch].startedAtMs=1;break;
 case "notDurable":{const r=JSON.parse(logs[ids.batch]);r.results[0].landings=false;logs[ids.batch]=JSON.stringify(r,null,2);break}
 case "untouchedDrift":maps[descriptor].set("untouched",dig("f"));break;
 }
 let error:unknown,result:any;
 try{result=await evaluateOpeningRetirement2V1({ticket,producerRun:ids.producer,coreRun:ids.core,o12Run:ids.o12,descriptorDigest:descriptor},{
 readRecord:async id=>structuredClone(records[id]),readLog:async id=>logs[id],
 coreBaseline:async()=>{coreCalls++;if(c.mode==="coreFailed")throw Error("core");const v=structuredClone(core);if(c.mode==="coreDrift"&&coreCalls>1)v.record.finishedAtMs=4;return v},
 checkStage:async()=>{stageCalls++;if(stageCalls>1&&held!==new Set([dig("a"),dig("b"),descriptor]).size)throw Error("not held");return c.mode==="stageDriftEnd"&&stageCalls>1?dig("f"):stageHash},
 publicationRows:async phase=>phase==="before"?{files:before,deletes:pins.entries.filter(x=>x.base===null).map(x=>x.path)}:{files:after,deletes:[]},
 withSnapshot:async(digest,body)=>{held++;try{return await body({read:async path=>maps[digest].get(path)??null,require:async()=>{},prove:async()=>{}})}finally{held--}},
 })}catch(e){error=e}
 const db=new Database(":memory:");db.run("CREATE TABLE checks(expected TEXT,actual TEXT)");const check=(x:any,y:any)=>db.run("INSERT INTO checks VALUES (?,?)",[JSON.stringify(x),JSON.stringify(y)]);
 check("finished",records[ids.producer].state);check(0,records[ids.producer].exitCode);check(opening2ProducerCommandV1(ticket,ids.core,ids.o12),records[ids.producer].command);check("finished",records[ids.batch].state);check(0,records[ids.batch].exitCode);check(opening2BatchCommandV1(ticket),records[ids.batch].command);
 check(true,core.record.finishedAtMs<=records[ids.batch].startedAtMs&&records[ids.producer].startedAtMs<=records[ids.batch].startedAtMs&&records[ids.batch].finishedAtMs<=records[ids.producer].finishedAtMs);check(false,c.mode==="coreFailed"||c.mode==="coreDrift");check(core.value.receipt.afterSnapshotDigest,core.value.descriptorDigest);
 const lines=logs[ids.producer].split(/\r?\n/).filter((x:string)=>x.startsWith("[jack-opening-retirement2-landing] "));check(1,lines.length);if(lines.length===1)check(receipt,JSON.parse(lines[0].slice("[jack-opening-retirement2-landing] ".length)));check(stage,c.mode==="stageDriftEnd"?dig("f"):stageHash);
 const rep=JSON.parse(logs[ids.batch]);check("landed",rep.status);check([pins.stage],rep.landed);check([],rep.left);check(1,rep.results.length);check("landed",rep.results[0].status);check(true,rep.results[0].landings);check([],rep.results[0].unpublished??[]);check(entries,rep.results[0].entries);
 for(const row of pins.entries){check(row.base,maps[dig("a")].get(row.path)??null);check(row.after,maps[dig("b")].get(row.path)??null);check(row.after,maps[descriptor].get(row.path)??null)}check(dig("d"),maps[dig("a")].get("untouched")??null);check(dig("d"),maps[dig("b")].get("untouched")??null);check(dig("d"),maps[descriptor].get("untouched")??null);
 const oracle=(db.query("SELECT COUNT(*) AS n FROM checks WHERE expected IS NOT actual").get() as any).n===0;db.close();expect(oracle).toBe(c.valid);expect(!error).toBe(oracle);if(c.valid){expect(result.coreEvidence).toEqual(core.value);expect(coreCalls).toBe(2)}
});

test("real adapter refuses absent producer evidence",async()=>{const workspace=join(import.meta.dirname,"../../../../../../..");await expect(verifyOpeningRetirement2LandingV1({workspace,producerRun:ids.producer,coreRun:ids.core,o12Run:ids.o12,descriptorDigest:dig("c"),signal:new AbortController().signal})).rejects.toThrow()});
