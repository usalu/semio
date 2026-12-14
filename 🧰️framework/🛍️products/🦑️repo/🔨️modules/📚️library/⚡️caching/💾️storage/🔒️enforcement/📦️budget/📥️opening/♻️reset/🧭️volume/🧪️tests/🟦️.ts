import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json";
import {imageRecoverySkipReasonV1,isImageRecoveryStillDueV1,imageSlack} from "../🟦️.ts";
test("measured image recovery eligibility is fail-closed",()=>{
 const db=new Database(":memory:");try{const oracle=db.query(`SELECT CASE WHEN ?1<0 OR ?2<0 OR ?3 IS NULL OR ?3<0 OR ?4<0 OR ?5<0 OR ?6<0 THEN 'measurement-unavailable' WHEN ?1<>?7 THEN 'recovery-device-mismatch' WHEN ?2=?1 THEN 'backing-unavailable' WHEN ?4>=?8 OR ?8>?5 OR ?4>?5 THEN 'recovery-pressure-unconfirmed' WHEN max(0,?6-?3-?9)<max(?10,((CAST(?6 AS INTEGER)/100)*CAST(?11 AS INTEGER)+((CAST(?6 AS INTEGER)%100)*CAST(?11 AS INTEGER)+99)/100)) THEN 'recovery-slack-insufficient' ELSE NULL END AS reason`);
 for(const row of fixture.cases){const value={...fixture.base,...row.patch},expected=(oracle.get(value.device,value.mountDevice,value.usedBytes,value.availableBytes,value.totalBytes,value.allocatedBytes,fixture.request.device,fixture.request.requiredFreeBytes,imageSlack.filesystemOverheadBytes,imageSlack.minimumSlackBytes,imageSlack.minimumSlackPercent) as {reason:string|null}).reason;expect(expected,row.id).toBe(row.reason);expect(imageRecoverySkipReasonV1(value as any,fixture.request as never),row.id).toBe(expected??undefined);expect(isImageRecoveryStillDueV1(value as any,fixture.request as never),row.id).toBe(expected===null);}
 }finally{db.close();}
});
