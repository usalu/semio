import{Database}from"bun:sqlite";
import cases from"./🔣️errors.json" with {type:"json"};
import{expect,test}from"bun:test";
import{withHostSealV1}from"../🟦️.ts";

test("the retained host pin is scoped and released even when the start fails",async()=>{
 const seal="a".repeat(64),released:string[]=[],environment={SEMIO_HOST_SEAL:seal,SEMIO_HOST_SEAL_ROOT:process.cwd()};
 const ports={repin:(root:string)=>{expect(root).toBe(process.cwd());return {token:"child",group:{door:{digest:"door"}}} as never;},release:(root:string,token:string)=>{expect(root).toBe(process.cwd());released.push(token);return true;}};
 await expect(withHostSealV1("root",environment,async next=>{expect(next.SEMIO_HOST_SEAL).toBeUndefined();expect(next.SEMIO_HOST_SEAL_ROOT).toBeUndefined();expect(next.SEMIO_SEALED_PARTITION_ROOT).toBe(process.cwd());expect(next.SEMIO_SEALED_PARTITION_PIN).toBe("child");expect(next.SEMIO_SEALED_PARTITION_DIGEST).toBe(seal);expect(next.SEMIO_SEALED_DOOR_DIGEST).toBe("door");throw Error("start failed");},ports)).rejects.toThrow("start failed");
 expect(released).toEqual(["child"]);expect(environment.SEMIO_HOST_SEAL).toBe(seal);
});

test("invalid and unavailable seals never start",async()=>{
 let starts=0,lookups=0;const ports={repin:()=>{lookups++;return undefined;},release:()=>true};
 for(const seal of ["bad","a".repeat(64)])await expect(withHostSealV1("root",{SEMIO_HOST_SEAL:seal},async()=>{starts++;},ports)).rejects.toThrow("no longer retained");
 expect(starts).toBe(0);expect(lookups).toBe(1);
});

 test("repin failures retain their cause and expose only bounded diagnostic codes",async()=>{
 const db=new Database(":memory:"),seal="a".repeat(64);let starts=0,releases=0;
 try{for(const row of cases){
  const cause=Object.assign(new Error("secret-token"),{code:row.code});
  const oracle=db.query("select case when ?1='SQLITE_BUSY' then 'SQLITE_BUSY' else 'unknown' end as value").get(row.code) as {value:string};
  expect(oracle.value).toBe(row.expected);
  const error=await withHostSealV1("root",{SEMIO_HOST_SEAL:seal},async()=>{starts++;},{repin:()=>{throw cause},release:()=>{releases++;return true}}).then(()=>undefined,error=>error);
  expect(error.cause).toBe(cause);expect(error.message).toContain(row.expected);expect(error.message).toContain(seal);expect(error.message).not.toContain("secret-token");expect(error.message).not.toContain("no longer retained");
 }expect(starts).toBe(0);expect(releases).toBe(0)}finally{db.close()}
});
