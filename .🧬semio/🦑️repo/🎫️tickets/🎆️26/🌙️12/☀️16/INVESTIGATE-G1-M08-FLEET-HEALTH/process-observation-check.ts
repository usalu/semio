import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {homedir} from "node:os";
import {join} from "node:path";
import {Database} from "bun:sqlite";
const candidate=join(homedir(),".l/3f08/c/1607f4ee4838/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/👁️observation/🟦️.ts"),source=readFileSync(candidate,"utf8");
assert.equal(createHash("sha256").update(source).digest("hex"),"6abbabc9d79cf90a39fe47113435b0a8d967d82d540e53905d6ba7f577b92a1d");
const subject=await import(candidate),fixture=JSON.parse(readFileSync(join(process.cwd(),"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💳️process-credit/🔣️.json"),"utf8"));
const db=new Database(":memory:"),sql=db.query("SELECT CASE WHEN ?1=?5 AND ?2=?6 AND ?3=?7 THEN MIN(?4,?8) ELSE 0 END AS credit");
for(const row of fixture.cases){const a=row.payer,b=row.service;assert.equal(subject.observedProcessCreditV1(a,b),row.credit);assert.deepEqual(sql.get(a.pid,a.startMs,a.bootAtMs,a.megabytes,b.pid,b.startMs,b.bootAtMs,b.megabytes),{credit:row.credit});}
const owner={pid:1,startMs:2,bootAtMs:3},sample={pid:10,startMs:20,bootAtMs:3,megabytes:500},proof={...owner,megabytes:600,processes:[sample]};
assert.equal(subject.validProcessObservationV1(owner,proof),true);
assert.equal(subject.validProcessObservationV1(owner,{...proof,startMs:4}),false);
assert.equal(subject.validProcessObservationV1(owner,{...proof,megabytes:499}),false);
assert.equal(subject.validProcessObservationV1(owner,{...proof,processes:[sample,sample]}),false);
for(const row of fixture.overlapCases){assert.equal(subject.observedTreeTotalsV1(row.rows),row.total);const credits=subject.observedTreeCreditsV1(row.rows,(grant:{reservedMegabytes:number})=>grant.reservedMegabytes);for(const[id,value] of Object.entries(row.credits)){const grant=row.rows.find((grant:{id:string})=>grant.id===id);assert.equal(credits.get(grant),value);}}
db.close();console.log(JSON.stringify({identityCases:fixture.cases.length,overlapCases:fixture.overlapCases.length,certificateChecks:4}));
