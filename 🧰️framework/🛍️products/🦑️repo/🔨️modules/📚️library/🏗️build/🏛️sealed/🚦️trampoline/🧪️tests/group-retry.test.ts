import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{sealedPolicyV1}from"../../🟦️.ts";
import{partitionRetryAllowedV1}from"../🟦️.ts";
import cases from"./group-retry.json"with{type:"json"};

const bound={follower:sealedPolicyV1.lock.followerMaximumMilliseconds,current:sealedPolicyV1.lock.currentMaximumMilliseconds,threeQuarters:sealedPolicyV1.lock.currentMaximumMilliseconds*3/4};
const value=(item:number|string):number=>typeof item==="number"?item:bound[item as keyof typeof bound];

test.each(cases)("a start chases the coherence of its group only when nothing serves it: $name",row=>{
 const input={attempt:row.attempt,accepted:row.accepted,driftedServed:row.driftedServed,coherent:row.coherent,served:row.served,elapsedMilliseconds:value(row.elapsedMs),lastAttemptMilliseconds:value(row.lastMs),current:row.current};
 expect(partitionRetryAllowedV1(input)).toBe(row.allowed);
 using database=new Database(":memory:");
 const oracle=database.query<{allowed:number},[number,number,number,number,number,number,number,number,number,number]>("SELECT (?1<4 AND ?2 AND NOT ?3 AND NOT ?4 AND (?5 OR NOT ?6) AND ?7+?8<CASE WHEN ?5 THEN ?9 ELSE ?10 END) AS allowed");
 expect(oracle.get(row.attempt,Number(row.accepted),Number(row.driftedServed),Number(row.coherent),Number(row.current),Number(row.served),input.elapsedMilliseconds,input.lastAttemptMilliseconds,bound.current,bound.follower)!.allowed===1).toBe(row.allowed);
});

test("the rule without the new inputs keeps the earlier bound of the start",()=>{
 const base={attempt:0,accepted:true,driftedServed:false,coherent:false,elapsedMilliseconds:0,current:false};
 expect(partitionRetryAllowedV1(base)).toBe(true);
 expect(partitionRetryAllowedV1({...base,elapsedMilliseconds:bound.follower})).toBe(false);
});
