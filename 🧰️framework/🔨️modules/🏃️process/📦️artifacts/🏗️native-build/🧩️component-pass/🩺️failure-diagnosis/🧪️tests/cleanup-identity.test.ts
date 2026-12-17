import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{nativeBuildCleanupFailureV1}from"../🟦️.ts";
import{NativeBuildReserveShortfallV1,retryNativeBuildLaneStorageV1}from"../../💾️storage-gate/🟦️.ts";
import rows from"./cleanup-identity.json" with{type:"json"};

test("only the identical primary is excluded from cleanup failures",()=>{
 using db=new Database(":memory:");const oracle=db.query("SELECT min(CAST(key AS INTEGER)) AS value FROM json_each(?1) WHERE NOT (?2 AND value='same')");
 for(const row of rows){const primary=Error("same message"),cleanup=row.cleanup.map(kind=>kind==="same"?primary:Error(kind==="equal"?primary.message:kind)),found=nativeBuildCleanupFailureV1(row.primaryFailed,primary,cleanup),index=found.failed?cleanup.indexOf(found.error):null;expect(index,row.name).toBe(row.distinct);expect(oracle.get(JSON.stringify(row.cleanup),Number(row.primaryFailed)),row.name).toEqual({value:row.distinct});}
});

test("only an attributed settled refusal reaches the existing lane recovery",async()=>{
 const primary=new NativeBuildReserveShortfallV1(3,4,"lane"),distinct=Error("cleanup"),events:string[]=[];let attempts=0;
 const result=await retryNativeBuildLaneStorageV1(async()=>{events.push("attempt");if(attempts++===0){const failure=nativeBuildCleanupFailureV1(true,primary,[primary]);if(failure.failed)throw new AggregateError([primary,failure.error]);throw primary;}return "ok";},{signal:new AbortController().signal,laneDevice:()=>"lane",recover:async()=>{events.push("recover");return true;}});
 expect(result).toBe("ok");expect(events).toEqual(["attempt","recover","attempt"]);
 const aggregate=new AggregateError([primary,distinct]);let recovered=false;await expect(retryNativeBuildLaneStorageV1(async()=>{throw aggregate;},{signal:new AbortController().signal,laneDevice:()=>"lane",recover:async()=>{recovered=true;return true;}})).rejects.toBe(aggregate);expect(recovered).toBe(false);expect(aggregate.errors).toEqual([primary,distinct]);
 const unattributed=new NativeBuildReserveShortfallV1(3,4);await expect(retryNativeBuildLaneStorageV1(async()=>{throw unattributed;},{signal:new AbortController().signal,laneDevice:()=>"lane",recover:async()=>{recovered=true;return true;}})).rejects.toBe(unattributed);expect(recovered).toBe(false);
});
