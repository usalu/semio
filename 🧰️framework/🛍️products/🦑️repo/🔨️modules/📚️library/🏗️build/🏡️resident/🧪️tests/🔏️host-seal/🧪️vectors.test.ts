/** 🧪️ Checks the host-seal locator against a neutral corpus and SQLite. */
import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{hostSealOfEnvironmentV1}from"../../🏗️composition/🌐️host/🟨️.mjs";
import{allowedEnvironmentV1}from"../../🏗️composition/🌐️host/🍎️launchd/🟨️.mjs";
import cases from"./🧫️cases.json";

test("only a retained-reader-shaped locator reaches the host",()=>{
 const db=new Database(":memory:");try{for(const row of cases){
  const actual=hostSealOfEnvironmentV1({SEMIO_SEALED_PARTITION_PIN:row.pin,SEMIO_SEALED_PARTITION_DIGEST:row.digest});
  const oracle=db.query<{allowed:number},[string,string]>("select length(?1)>0 and length(?2)=64 and ?2 not glob '*[^0-9a-f]*' as allowed").get(row.pin,row.digest)!;
  expect(actual!==undefined).toBe(row.expected);expect(actual!==undefined).toBe(Boolean(oracle.allowed));if(actual!==undefined)expect(actual).toBe(row.digest);
 }}finally{db.close();}
});

test("launchd keeps the locator and removes caller custody",()=>{
 const digest=cases[0]!.digest,environment=allowedEnvironmentV1({SEMIO_HOST_SEAL:digest,SEMIO_SEALED_PARTITION_PIN:"reader",SEMIO_SEALED_PARTITION_ROOT:"/r",SEMIO_SEALED_PARTITION_DIGEST:digest,SEMIO_SEALED_DOOR_DIGEST:digest,SEMIO_SCRIPT_PROCESS_INVOCATION:"private"});
 expect(environment).toEqual({SEMIO_HOST_SEAL:digest});
});
