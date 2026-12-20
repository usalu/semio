import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🔣️bounded.json";
import {boundNativeFailedBirthSettlementV1,nativeImageCleanupProtocolV1,readNativeNoAppendFundingRefusalV1} from "../🟦️.ts";

test.each(cases.cases)("a failed funded birth retirement is bounded: $name",async row=>{
 using db=new Database(":memory:");
 const oracle=db.query("SELECT CASE WHEN ?1 IS NULL OR ?1>=?2 THEN 'bounded' WHEN ?3 THEN 'rejected' ELSE 'settled' END").values(row.settleAfter,row.bound,Number(row.rejects===true))[0]![0];
 expect(oracle).toBe(row.outcome);
 const work=new Promise<string>((resolve,reject)=>{if(row.settleAfter!==null)setTimeout(()=>row.rejects?reject(Error("late")):resolve("done"),row.settleAfter);});
 const outcome=await boundNativeFailedBirthSettlementV1(work,row.bound).then(()=>"settled",error=>(error as Error).message==="late"?"rejected":/did not settle/u.test((error as Error).message)?"bounded":"other");
 expect(outcome).toBe(row.outcome);
});

test("the declared bound of a failed birth retirement is finite and longer than the reserve of a disposable image",()=>{
 const protocol=nativeImageCleanupProtocolV1() as unknown as {failedBirthSettlementMilliseconds:number;disposableReserveMilliseconds:number};
 expect(Number.isSafeInteger(protocol.failedBirthSettlementMilliseconds)).toBe(true);
 expect(protocol.failedBirthSettlementMilliseconds).toBeGreaterThan(protocol.disposableReserveMilliseconds);
});

test("unissued errors cannot assert a settled no-append funding refusal",()=>{
 for(const value of [undefined,null,Error("Original parent child allocation already held"),{cause:Error("contention"),leaseDirectory:"/leases",resource:"native-storage:x"}])expect(readNativeNoAppendFundingRefusalV1(value)).toBeUndefined();
});
