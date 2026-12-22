import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import {AdmissionTempfailErrorV1} from "../../../🎟️admission/🔁️tempfail/🟦️.ts";
import {settledAdmissionWaitV1,settledAdmissionContinuationV1,readSettledAdmissionWaitV1} from "../../🔁️settled-wait/🟦️.ts";

test("only actual typed admission failures become settled wait values",()=>{
 const db=new Database(":memory:");try{db.exec("create table expected(kind text,accepted integer)");for(const row of fixture.cases)db.query("insert into expected values (?,?)").run(row.kind,Number(row.accepted));
 for(const row of fixture.cases){const error=row.kind==="typed"?new AdmissionTempfailErrorV1("wait"):row.kind==="plain"?Error("wait"):{cause:{version:1,kind:"cargo-admission-tempfail",status:101}};let result:unknown;try{result=settledAdmissionWaitV1(error);}catch{}const expected=(db.query("select accepted from expected where kind=?").get(row.kind) as {accepted:number}).accepted===1;expect(result!==undefined).toBe(expected);if(expected){expect(readSettledAdmissionWaitV1(result)).toBe(error);expect(readSettledAdmissionWaitV1({...result as object})).toBeUndefined();}}
 }finally{db.close();}
});

test("the wait remains branded before and after the drained continuation",async()=>{const failure=new AdmissionTempfailErrorV1("wait");let closed=0;const continuation=settledAdmissionContinuationV1(failure,async()=>{closed++;});expect(readSettledAdmissionWaitV1(continuation)).toBe(failure);const result=await continuation();expect(closed).toBe(1);expect(readSettledAdmissionWaitV1(result)).toBe(failure);});
