import {expect,test} from "bun:test";
import Ajv from "ajv";
import {newHostCapacityIdV1,parseHostLockOwnerV1} from "../../🎫️gate/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./lock-owner.json" with {type:"json"};

test("host lock owner schema admits the physical producer and rejects malformed tokens",()=>{
 const validate=new Ajv().compile(schema.definitions.LockOwner);
 const actualId=newHostCapacityIdV1();
 for(const id of [...fixture.validIds,actualId]){
  for(const row of fixture.numbers){
   const wire=row.pid+":"+row.atMs+":"+id,decimal=/^(?:0|[1-9][0-9]*)$/u;
   const safe=decimal.test(row.pid)&&decimal.test(row.atMs)&&Number(row.pid)>0&&Number.isSafeInteger(Number(row.pid))&&Number.isSafeInteger(Number(row.atMs));
   expect(safe).toBe(row.accept);
   expect(Boolean(validate(wire))&&safe).toBe(row.accept);
   expect(parseHostLockOwnerV1(wire)).toEqual(row.accept?{pid:Number(row.pid),atMs:Number(row.atMs)}:undefined);
  }
 }
 for(const id of fixture.invalidIds){const wire="123:0:"+id;expect(validate(wire)).toBe(false);expect(parseHostLockOwnerV1(wire)).toBeUndefined();}
});
