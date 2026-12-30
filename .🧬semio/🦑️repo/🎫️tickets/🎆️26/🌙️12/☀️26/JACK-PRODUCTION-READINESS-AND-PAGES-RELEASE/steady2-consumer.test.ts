import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./steady2-consumer.cases.json";
import schema from "./steady2-consumer.schema.json";
import pins from "./core2-steady-pins.json";
import {evaluateCoreSteady2V1,steady2BatchCommandV1,steady2ProducerCommandV1} from "./steady2-consumer-core";
const ids={prior:"20000101T000000000Z-1-aaaaaa",batch:"20000101T000000001Z-2-bbbbbb",producer:"20000101T000000002Z-3-cccccc"};
const dig=(x:string)=>x.repeat(64),stage="35fadbba2c990d21c5ddc55dfffa04df771396b81d8f68c65195afa166d196b1";
const priorEntries=[{path:"x",op:"write",base:null,after:dig("a"),area:"other"}];
const entries=pins.candidate.map(x=>({path:x.path,op:"write",base:x.base,after:x.after,area:"other"}));
const receipt={schema:"semio.jack.core-steady-landing/v2",priorRun:ids.prior,batchRun:ids.batch,stageSha256:stage,beforeSnapshotDigest:dig("a"),afterSnapshotDigest:dig("b")};
const report=(id:string)=>JSON.stringify({version:1,status:"landed",landed:[id],left:[],results:[{id,status:"landed",mode:"land",landings:true,rollback:"rollback-proof",entries:id==="pw2"?entries:priorEntries,unpublished:[]}]},null,2);
const line=(x:any)=>"[jack-core-steady2-landing] "+JSON.stringify(x);
test("fixture is valid",()=>expect(new Ajv({strict:false}).validate(schema,cases)).toBe(true));
for(const c of cases)test(c.name,async()=>{
 const ticket="ticket",records:any={
 [ids.prior]:{id:ids.prior,command:steady2BatchCommandV1(ticket,"o12"),state:"finished",exitCode:0,startedAtMs:1,finishedAtMs:2},
 [ids.batch]:{id:ids.batch,command:steady2BatchCommandV1(ticket,"pw2"),state:"finished",exitCode:0,startedAtMs:4,finishedAtMs:5},
 [ids.producer]:{id:ids.producer,command:steady2ProducerCommandV1(ticket,ids.prior),state:"finished",exitCode:0,startedAtMs:3,finishedAtMs:6}};
 const logs:any={[ids.prior]:report("o12"),[ids.batch]:report("pw2"),[ids.producer]:line(receipt)};
 const before=pins.candidate.filter(x=>x.base!==null).map(x=>({path:x.path,sha:x.base!})),after=pins.candidate.map(x=>({path:x.path,sha:x.after}));
 before.push({path:"r-untouched",sha:dig("d")});after.push({path:"r-untouched",sha:dig("d")});
 const maps:any={[dig("a")]:new Map(before.map(x=>[x.path,x.sha])),[dig("b")]:new Map(after.map(x=>[x.path,x.sha])),[dig("c")]:new Map(after.map(x=>[x.path,x.sha]))};
 let stageHash=stage,stageCalls=0,held=0;const descriptor=c.mode==="sameDescriptor"?dig("b"):dig("c");
 switch(c.mode){
 case "priorWrongEntry":{const r=JSON.parse(logs[ids.prior]);r.results[0].entries[0].after=dig("f");logs[ids.prior]=JSON.stringify(r,null,2);break}
 case "batchFailed":records[ids.batch].exitCode=1;break;
 case "wrongCommand":records[ids.batch].command+=" --other";break;
 case "noMarker":logs[ids.producer]="";break;
 case "duplicateMarker":logs[ids.producer]+="\n"+line(receipt);break;
 case "wrongPrior":logs[ids.producer]=line({...receipt,priorRun:ids.batch});break;
 case "unpublished":{const r=JSON.parse(logs[ids.batch]);r.results[0].unpublished=["x"];logs[ids.batch]=JSON.stringify(r,null,2);break}
 case "wrongEntry":{const r=JSON.parse(logs[ids.batch]);r.results[0].entries[0].after=dig("f");logs[ids.batch]=JSON.stringify(r,null,2);break}
 case "postDrift":maps[dig("b")].delete(after[0].path);break;
 case "descriptorDrift":maps[dig("c")].set(after[0].path,dig("f"));break;
 case "stageDrift":stageHash=dig("f");break;
 case "runningProducer":records[ids.producer].state="running";break;
 case "wrongOrder":records[ids.prior].finishedAtMs=5;break;
 case "untouchedDrift":maps[descriptor].set("r-untouched",dig("f"));break;
 case "notDurable":{const r=JSON.parse(logs[ids.batch]);r.results[0].landings=false;logs[ids.batch]=JSON.stringify(r,null,2);break}
 }
 let error:unknown;
 try{await evaluateCoreSteady2V1({ticket,producerRun:ids.producer,priorRun:ids.prior,descriptorDigest:descriptor},{
 priorEntries:async()=>priorEntries.map(({path,op,base,after})=>({path,op,base,after})),
 readRecord:async id=>structuredClone(records[id]),readLog:async id=>logs[id],
 checkStage:async()=>{stageCalls++;if(stageCalls>1&&held!==new Set([dig("a"),dig("b"),descriptor]).size)throw Error("snapshots not held during recheck");return c.mode==="stageDriftEnd"&&stageCalls>1?dig("f"):stageHash},
 publicationRows:async phase=>phase==="before"?{files:before,deletes:pins.candidate.filter(x=>x.base===null).map(x=>x.path)}:{files:after,deletes:[]},
 withSnapshot:async(digest,body)=>{held++;try{return await body({read:async path=>maps[digest].get(path)??null,require:async()=>{},prove:async()=>{}})}finally{held--}},
 })}catch(e){error=e}
 const db=new Database(":memory:");db.run("CREATE TABLE checks(expected TEXT, actual TEXT)");const check=(x:any,y:any)=>db.run("INSERT INTO checks VALUES (?,?)",[JSON.stringify(x),JSON.stringify(y)]);
 check("finished",records[ids.producer].state);check(0,records[ids.producer].exitCode);check(steady2ProducerCommandV1(ticket,ids.prior),records[ids.producer].command);check("finished",records[ids.prior].state);check(0,records[ids.prior].exitCode);check(steady2BatchCommandV1(ticket,"o12"),records[ids.prior].command);check("finished",records[ids.batch].state);check(0,records[ids.batch].exitCode);check(steady2BatchCommandV1(ticket,"pw2"),records[ids.batch].command);check(true,records[ids.prior].finishedAtMs<=records[ids.batch].startedAtMs&&records[ids.producer].startedAtMs<=records[ids.batch].startedAtMs&&records[ids.batch].finishedAtMs<=records[ids.producer].finishedAtMs);
 const lines=logs[ids.producer].split(/\r?\n/).filter((x:string)=>x.startsWith("[jack-core-steady2-landing] "));check(1,lines.length);if(lines.length===1){const got=JSON.parse(lines[0].slice("[jack-core-steady2-landing] ".length));check(receipt,got)}check(stage,c.mode==="stageDriftEnd"?dig("f"):stageHash);
 for(const id of [ids.prior,ids.batch]){const r=JSON.parse(logs[id]),wanted=id===ids.prior?"o12":"pw2";check("landed",r.status);check([wanted],r.landed);check([],r.left);check(1,r.results.length);check("landed",r.results[0].status);check(true,r.results[0].landings);check("rollback-proof",r.results[0].rollback);check([],r.results[0].unpublished??[]);if(wanted==="pw2")check(entries,r.results[0].entries);else check(priorEntries,r.results[0].entries)}
 for(const row of pins.candidate){check(row.base,maps[dig("a")].get(row.path)??null);check(row.after,maps[dig("b")].get(row.path)??null);check(row.after,maps[descriptor].get(row.path)??null)}
 check(dig("d"),maps[dig("a")].get("r-untouched")??null);check(dig("d"),maps[dig("b")].get("r-untouched")??null);check(dig("d"),maps[descriptor].get("r-untouched")??null);
 const oracle=(db.query("SELECT COUNT(*) AS n FROM checks WHERE expected IS NOT actual").get() as any).n===0;db.close();expect(oracle).toBe(c.valid);expect(!error).toBe(oracle);
});
