import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./core-successor-proof.schema.json";
import pins from "./core-steady-pins.json";
import vectors from "./core-successor-cases.json";
import {validateCoreSuccessorV1} from "./core-steady-proof";
const hex=(c:string)=>c.repeat(64);
function value(){
 const rBefore=pins.r.map(x=>({...x})),candidateBefore=pins.candidate.map(x=>({path:x.path,sha256:x.base})),candidateAfter=pins.candidate.map(x=>({path:x.path,sha256:x.after}));
 const after=new Map(candidateAfter.map(x=>[x.path,x.sha256]));
 return {version:1,capsuleInventorySha256:pins.capsuleInventorySha256,rInventorySha256:pins.rInventorySha256,landingRun:"20000101T000000000Z-1-fixture",landingState:"finished",landingExitCode:0,beforeSnapshotDigest:hex("a"),afterSnapshotDigest:hex("b"),rBefore,rAfter:rBefore.map(x=>({...x,sha256:after.get(x.path)??x.sha256})),candidateBefore,candidateAfter};
}
function alter(v:any,action:string){
 switch(action){
 case "extraR":v.rAfter.push({path:"unknown",sha256:hex("a")});break;
 case "changedR":v.rAfter[3].sha256=hex("a");break;
 case "missingR":v.rAfter.pop();break;
 case "badBase":v.candidateBefore[0].sha256=hex("a");break;
 case "badAfter":v.candidateAfter[2].sha256=hex("a");break;
 case "duplicate":v.candidateAfter.push(v.candidateAfter[0]);break;
 case "failed":v.landingExitCode=1;break;
 case "running":v.landingState="running";break;
 case "badCapsule":v.capsuleInventorySha256=hex("a");break;
 case "badSnapshot":v.afterSnapshotDigest="short";break;
 }
 return v;
}
const ajv=new Ajv({strict:false});const check=ajv.compile(schema);
function oracle(v:any):boolean{
 if(!check(v))return false;
 const db=new Database(":memory:");
 db.run("CREATE TABLE expected (group_name TEXT,path TEXT,sha TEXT,PRIMARY KEY(group_name,path))");
 db.run("CREATE TABLE observed (group_name TEXT,path TEXT,sha TEXT,PRIMARY KEY(group_name,path))");
 const insert=db.prepare("INSERT INTO expected VALUES (?,?,?)"),got=db.prepare("INSERT INTO observed VALUES (?,?,?)");
 const after=new Map(pins.candidate.map(x=>[x.path,x.after]));
 for(const r of pins.r){insert.run("rBefore",r.path,r.sha256);insert.run("rAfter",r.path,after.get(r.path)??r.sha256)}
 for(const c of pins.candidate){insert.run("candidateBefore",c.path,c.base);insert.run("candidateAfter",c.path,c.after)}
 try{for(const group of ["rBefore","rAfter","candidateBefore","candidateAfter"])for(const r of v[group])got.run(group,r.path,r.sha256)}catch{return false}
 const n=(db.query("SELECT COUNT(*) AS n FROM (SELECT * FROM expected EXCEPT SELECT * FROM observed UNION ALL SELECT * FROM (SELECT * FROM observed EXCEPT SELECT * FROM expected))").get() as any).n;
 return n===0&&v.capsuleInventorySha256===pins.capsuleInventorySha256&&v.rInventorySha256===pins.rInventorySha256;
}
for(const c of vectors.cases)test(c.name,()=>{const v=alter(value(),c.action);expect(oracle(v)).toBe(c.valid);expect(validateCoreSuccessorV1(v)).toBe(c.valid)});

import oldPins from "./core-successor-pins.json";
test("reject frozen core-short postimages",()=>{const v=value();v.candidateAfter=oldPins.candidate.map(x=>({path:x.path,sha256:x.after}));expect(validateCoreSuccessorV1(v)).toBe(false);expect(oracle(v)).toBe(false)});
