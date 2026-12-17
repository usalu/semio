import {expect,test} from "bun:test";
import {PreAckCustody} from "./typed-download-preack-custody-dec13.ts";
const origin={receiver:3,operation:9007199254740993n,generation:9007199254740995n,sequence:9,attempt:2};
test("captures exact old activation before ACK and preserves it across delivery",()=>{
 const events:string[]=[], old={activation:7}, successor={activation:8};let current=old;
 const owner=new PreAckCustody(2,t=>{events.push("capture");expect(t).toEqual(origin);return current;});
 owner.retain(origin,"metadata");events.push("ack");current=successor;
 expect(owner.take(3,origin.operation)?.port).toBe(old);expect(owner.take(3,origin.operation)).toBeUndefined();expect(events).toEqual(["capture","ack"]);
});
test("capture failure and token conflict cannot hand off or ACK a successor",()=>{
 let fail=true;const owner=new PreAckCustody(2,()=>{if(fail)throw Error("retired");return {activation:7};});
 expect(()=>owner.retain(origin,"metadata")).toThrow("retired");expect(owner.take(3,origin.operation)).toBeUndefined();
 fail=false;owner.retain(origin,"metadata");expect(()=>owner.retain({...origin,attempt:3},"metadata")).toThrow("identity-conflict");expect(owner.take(3,origin.operation)?.origin).toEqual(origin);
});
