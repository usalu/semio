import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import vectors from "./compiler-private-wait.json";
import schema from "./compiler-private-wait.schema.json";
import {createPrivateWaitScopeV1, privateWaitDecisionV1} from "./compiler-private-wait.ts";

test("private admission is issued, exact, live and revoked on every turn",()=>{
 expect(new Ajv2020().compile(schema)(vectors)).toBe(true);
 using db=new Database(":memory:");
 const query=db.query("SELECT CASE WHEN json_extract(?1,'$.cancelled') THEN 'cancel' WHEN json_extract(?1,'$.waitSeconds')<120 THEN 'wait' WHEN json_extract(?1,'$.issued') AND json_extract(?1,'$.sameConnection') AND json_extract(?1,'$.live') AND json_extract(?1,'$.holding') AND json_extract(?1,'$.sameAttempt') AND json_extract(?1,'$.sameStore') AND json_extract(?1,'$.sameProfile') AND json_extract(?1,'$.sameOwner') AND json_extract(?1,'$.sameGeneration') THEN 'wait' ELSE 'tempfail' END AS result");
 for(const row of vectors.cases){
  const scope=createPrivateWaitScopeV1({attempt:"a",store:"device:inode",profile:"release",owner:"pid:start",generation:"g",connection:"c"});
  if(!row.live)scope.revoke();if(!row.holding)scope.release();
  const proof=row.issued?scope.proof:{};
  const current={attempt:row.sameAttempt?"a":"b",store:row.sameStore?"device:inode":"foreign",profile:row.sameProfile?"release":"dev",owner:row.sameOwner?"pid:start":"pid:reused",generation:row.sameGeneration?"g":"new",connection:row.sameConnection?"c":"other"};
  expect(privateWaitDecisionV1(proof,current,row.waitSeconds,row.cancelled),row.id).toBe(row.expected);
  expect((query.get(JSON.stringify(row)) as {result:string}).result,row.id).toBe(row.expected);
 }
});

test("a previously private wait is revoked when custody ends",()=>{
 const current={attempt:"a",store:"device:inode",profile:"release",owner:"pid:start",generation:"g",connection:"c"};
 const claim=createPrivateWaitScopeV1(current);
 expect(privateWaitDecisionV1(claim.proof,current,120,false)).toBe("wait");
 claim.release();
 expect(privateWaitDecisionV1(claim.proof,current,121,false)).toBe("tempfail");
 expect(privateWaitDecisionV1(claim.proof,current,121,true)).toBe("cancel");
 expect(privateWaitDecisionV1({...claim.proof},current,121,false)).toBe("tempfail");
});
