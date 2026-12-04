/** 🧯️ Contract: after the running writer retires optional leaves, its quota takes the recounted bytes (`rebase`), so a reservation that the full quota declined as `retained-quota` is admitted again, and a count above the maximum is refused. */
import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";

const text=readFileSync(new URL("../../🟨️.mjs",import.meta.url),"utf8"),start=text.indexOf("export function createBuildGraphOptionalQuotaV1"),end=text.indexOf("\n}\n",start)+3,body=text.slice(start,end).replace("export function","function");
const create=new Function("validateJsonSchemaSubset","quotaSchema","schema",body+"\nreturn createBuildGraphOptionalQuotaV1;")(()=>[],{},{}) as (state:object,check?:()=>void)=>{usedBytes:number;rebase(used:number,available:number):void;reserve(request:{peakBytes:number;retainedDeltaBytes:number},onDecline?:(reason:string)=>void):{commit():void;release():void}|undefined};

test("a full quota declines, rebase to the recounted bytes admits again",()=>{
 const quota=create({maximumBytes:100,usedBytes:95,availableBytes:1000,minimumAvailableBytes:10}),reasons:string[]=[];
 expect(quota.reserve({peakBytes:20,retainedDeltaBytes:20},reason=>reasons.push(reason))).toBeUndefined();
 expect(reasons).toEqual(["retained-quota"]);
 quota.rebase(40,1000);
 const reservation=quota.reserve({peakBytes:20,retainedDeltaBytes:20},reason=>reasons.push(reason));
 expect(reservation).toBeDefined();reservation!.commit();
 expect(quota.usedBytes).toBe(60);expect(reasons).toEqual(["retained-quota"]);
});

test("rebase refuses a count above the maximum or an inexact one",()=>{
 const quota=create({maximumBytes:100,usedBytes:0,availableBytes:1000,minimumAvailableBytes:10});
 expect(()=>quota.rebase(101,1000)).toThrow();expect(()=>quota.rebase(1.5,1000)).toThrow();expect(()=>quota.rebase(1,-1)).toThrow();
});
