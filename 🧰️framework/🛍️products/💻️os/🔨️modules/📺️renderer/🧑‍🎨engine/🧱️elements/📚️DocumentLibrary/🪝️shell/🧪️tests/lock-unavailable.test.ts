import {expect,mock,test} from "bun:test";
import {Database} from "bun:sqlite";
import {memoryRecordStoreV1} from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import fixture from "./lock-unavailable.json" with {type:"json"};

const records=memoryRecordStoreV1();
mock.module("../../../../../../🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts",()=>({openIndexedRecordStoreV1:async()=>records}));

test("a callable but denied Web Locks manager starts the unstored editor",async()=>{
 const oracle=new Database(":memory:");oracle.run("CREATE TABLE refusal (name TEXT, result TEXT)");oracle.run("INSERT INTO refusal VALUES (?,?)",[fixture.error,fixture.expected]);
 const nav=Object.getOwnPropertyDescriptor(globalThis,"navigator"),previous=console.error;Object.defineProperty(globalThis,"navigator",{value:{locks:{request:async()=>{throw new DOMException("denied",fixture.error);}}},configurable:true});console.error=()=>{};
 try{const {documentsForShellV1}=await import("../🟦️.tsx"),shell=documentsForShellV1({}),handle={createApp:async()=>17,loadAppDocumentArchive:async()=>{},readAppDocumentArchive:async()=>({})},app={id:"test",io:{artifactSchema:"drawing"}};
  const result=await shell.shellBrowserStartupV1(true,handle as never,app as never,[app as never],"en"),expected=oracle.query("SELECT result FROM refusal WHERE name=?").get(fixture.error) as {result:string};
  expect(result?.instanceId).toBe(17);expect(shell.documentLibraryViewV1.snapshot().unstored).toBe(expected.result==="unstored");
 }finally{records.outdate();console.error=previous;if(nav)Object.defineProperty(globalThis,"navigator",nav);else Reflect.deleteProperty(globalThis,"navigator");oracle.close();}
});

test("denied editor lock for an existing entry starts the unstored editor",async()=>{
 const {createBrowserStoreV1}=await import("../../../../../../🏪️store/🌐️browser-store/🟦️.ts"),{withBrowserCustodyV1}=await import("../../../../../../🏪️store/🌐️browser-store/🔒️custody/🟦️.ts");
 const seed=await createBrowserStoreV1(records),locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 await withBrowserCustodyV1(locks,"existing",async permit=>{const {generation}=await seed.reserveCustody("existing",permit);await seed.createReserved("existing","Saved","drawing",undefined,generation,permit);expect((await seed.write("existing",new Uint8Array([8,6]),null,{custody:{generation,permit}})).ok).toBe(true);});seed.close();
 const nav=Object.getOwnPropertyDescriptor(globalThis,"navigator"),previous=console.error;Object.defineProperty(globalThis,"navigator",{value:{locks:{request:async()=>{throw new DOMException("denied",fixture.error);}}},configurable:true});console.error=()=>{};
 try{const {documentsForShellV1}=await import("../🟦️.tsx"),shell=documentsForShellV1({}),handle={createApp:async()=>18,loadAppDocumentArchive:async()=>{},readAppDocumentArchive:async()=>({})},app={id:"test",io:{artifactSchema:"drawing"}};
  const result=await shell.shellBrowserStartupV1(true,handle as never,app as never,[app as never],"en");expect(result?.instanceId).toBe(18);expect(shell.documentLibraryViewV1.snapshot().unstored).toBe(true);
  const check=await createBrowserStoreV1(records);expect((await check.read("existing"))?.bytes).toEqual(new Uint8Array([8,6]));check.close();
 }finally{records.outdate();console.error=previous;if(nav)Object.defineProperty(globalThis,"navigator",nav);else Reflect.deleteProperty(globalThis,"navigator");}
});

test("an occupied writer lock remains a viewer without claiming storage",async()=>{
 const {createBrowserTabV1}=await import("../../../../../../🏪️store/🌐️browser-store/🤝️handover/🟦️.ts");let claims=0;
 const tab=createBrowserTabV1({store:{claim:async()=>{claims++;return 1;}},locks:{request:async(_name:unknown,_options:unknown,run:(lock:null)=>unknown)=>run(null)} as never,channel:{postMessage:()=>{},addEventListener:()=>{}} as never,hooks:{handOver:async()=>true,handedOver:()=>{},lost:()=>{}},tab:"viewer"});
 expect(await tab.claim("existing")).toEqual({role:"viewer"});expect(claims).toBe(0);
});
