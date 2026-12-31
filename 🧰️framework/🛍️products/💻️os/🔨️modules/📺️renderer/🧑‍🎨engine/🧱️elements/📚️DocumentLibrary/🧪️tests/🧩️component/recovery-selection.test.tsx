import {runInNewContext} from "node:vm";
import cases from "./recovery-selection.fixture.json";
import {cleanup,fireEvent,render,screen,waitFor} from "@testing-library/react";
import {afterEach,expect,it,vi} from "vitest";
import {createBrowserStoreV1,memoryRecordStoreV1} from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import {browserLibraryV1} from "../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import {withActiveBrowserCustodyV1} from "../../../../../../🏪️store/🌐️browser-store/🔒️custody/🧱️active/🟦️.ts";
import {encodeDocumentArchiveBytes} from "@semio-tech/framework/wire-contracts";
import {browserRecoverySelectionV1,documentsForShellV1} from "../../🪝️shell/🟦️.tsx";
import {readLastDocumentV1,takeRecoveryIntentV1} from "../../🧭️session/🟦️.ts";

const records=vi.hoisted(()=>({current:undefined as unknown}));
vi.mock("../../../../../../🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts",()=>({openIndexedRecordStoreV1:async()=>records.current}));
afterEach(()=>{cleanup();vi.unstubAllGlobals();vi.restoreAllMocks();localStorage.clear();sessionStorage.clear();});

it.each([["Open the previous copy",2],["Open the last version that opened",1]] as const)("stalled recovery opens the chosen stored version: %s",async(label,revision)=>{
 const held=new Map<string,symbol>(),locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>{if(held.has(name))return run(null);const token=Symbol();held.set(name,token);try{return await run({name,mode:"exclusive"});}finally{if(held.get(name)===token)held.delete(name);}}};
 vi.stubGlobal("navigator",{...navigator,locks});vi.spyOn(console,"error").mockImplementation(()=>{});
 const memory=memoryRecordStoreV1();records.current=memory;const store=await createBrowserStoreV1(memory),library=browserLibraryV1(store,{get:async()=>undefined,pin:async()=>{},hold:async()=>[],acknowledge:async()=>({released:0,retained:0})},()=>"source",locks as never);
 const archive=(value:number)=>encodeDocumentArchiveBytes({parent_pack:[value],parent_spr:[1],members:[]} as never);const versions=[archive(1),archive(2),archive(3)];
 await library.create("Drawing","s.draw");
 for(let i=0;i<versions.length;i++){await withActiveBrowserCustodyV1(store,locks as never,"source",scope=>store.write("source",versions[i]!,i===0?null:i,{custody:scope.custody}));if(i===0)expect(await store.prove("source",versions[i]!)).toBe(true);}
 const sourceBefore=await store.read("source");
 const shell=documentsForShellV1({}),app={id:"s.test.drawing@1/core#editor",role:"editor",io:{artifactSchema:"s.draw"}},handle={pluginId:"test",createApp:async()=>1,destroyApp:async()=>{},loadAppDocumentArchive:async()=>{throw new Error("cannot open");},readAppDocumentArchive:async()=>({})};
 shell.documentLibraryViewV1.bind({activeKey:()=>null,primaryApp:()=>app,programs:()=>[]} as never);
 expect(await shell.shellBrowserStartupV1(true,handle as never,app as never,[app as never],"en")).toBeNull();
 render(<shell.ShellDocumentLibraryV1 locale="en"/>);const button=await screen.findByRole("button",{name:new RegExp(label)});fireEvent.click(button);
 await waitFor(async()=>expect((await store.list()).length).toBe(2));const copy=(await store.list()).find(row=>row.id!=="source")!;
 expect(Array.from((await store.read(copy.id))!.bytes)).toEqual(Array.from(versions[revision-1]!));expect(await store.read("source")).toEqual(sourceBefore);await waitFor(()=>expect(readLastDocumentV1(()=>localStorage,()=>sessionStorage)).toBe(copy.id));expect(takeRecoveryIntentV1(()=>sessionStorage)).toBe(copy.id);
});


it("startup recovery cover opens the previous stored checkpoint",async()=>{
 const held=new Map<string,symbol>(),locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>{if(held.has(name))return run(null);const token=Symbol();held.set(name,token);try{return await run({name,mode:"exclusive"});}finally{if(held.get(name)===token)held.delete(name);}}};
 vi.stubGlobal("navigator",{...navigator,locks});vi.spyOn(console,"error").mockImplementation(()=>{});
 const scheduled=new Map<number,()=>void>(),native=globalThis.setTimeout;vi.spyOn(globalThis,"setTimeout").mockImplementation(((run:()=>void,delay?:number,...args:unknown[])=>{if(delay===4000||delay===20000){scheduled.set(delay,run);return delay as never;}return native(run,delay,...args) as never;}) as typeof setTimeout);
 const memory=memoryRecordStoreV1();records.current=memory;const store=await createBrowserStoreV1(memory),library=browserLibraryV1(store,{get:async()=>undefined,pin:async()=>{},hold:async()=>[],acknowledge:async()=>({released:0,retained:0})},()=>"source",locks as never);
 const archive=(value:number)=>encodeDocumentArchiveBytes({parent_pack:[value],parent_spr:[1],members:[]} as never),versions=[archive(1),archive(2),archive(3)];await library.create("Drawing","s.draw");
 for(let i=0;i<versions.length;i++){await withActiveBrowserCustodyV1(store,locks as never,"source",scope=>store.write("source",versions[i]!,i===0?null:i,{custody:scope.custody}));if(i===0)expect(await store.prove("source",versions[i]!)).toBe(true);}
 const sourceBefore=await store.read("source");
 const loading=Promise.withResolvers<void>(),entered=Promise.withResolvers<void>(),shell=documentsForShellV1({}),app={id:"s.test.drawing@1/core#editor",role:"editor",io:{artifactSchema:"s.draw"}},handle={pluginId:"test",createApp:async()=>1,destroyApp:async()=>{},loadAppDocumentArchive:async()=>{entered.resolve();await loading.promise;},readAppDocumentArchive:async()=>({})};
 const startup=shell.shellBrowserStartupV1(true,handle as never,app as never,[app as never],"en");await entered.promise;
 try{scheduled.get(4000)!();scheduled.get(20000)!();fireEvent.click(screen.getByRole("button",{name:"Open the previous copy"}));
  await waitFor(async()=>expect((await store.list()).length).toBe(2));const copy=(await store.list()).find(row=>row.id!=="source")!;expect(Array.from((await store.read(copy.id))!.bytes)).toEqual(Array.from(versions[1]!));expect(await store.read("source")).toEqual(sourceBefore);await waitFor(()=>expect(readLastDocumentV1(()=>localStorage,()=>sessionStorage)).toBe(copy.id));expect(takeRecoveryIntentV1(()=>sessionStorage)).toBe(copy.id);
 }finally{loading.reject(new Error("test finished"));await startup;}
});

it("retains the exact stored recovery identity and refuses malformed values",()=>{
 const bytes=Uint8Array.of(0,127,255),version={revision:7,savedAt:123.5,bytes};
 for(const kind of ["previous","proven"] as const){
  const selection=browserRecoverySelectionV1(kind,version);
  expect(selection).toEqual({kind,revision:7,savedAt:123.5,bytes});
  expect(selection?.bytes).toBe(bytes);
 }
 const otherRealm=runInNewContext("new Uint8Array([5, 6])");
 expect(browserRecoverySelectionV1("previous",{revision:2,savedAt:3,bytes:otherRealm})?.bytes).toBe(otherRealm);
 for(const value of [null,undefined,"old bytes",{}, {revision:0,savedAt:1,bytes}, {revision:1.5,savedAt:1,bytes}, {revision:1,savedAt:NaN,bytes}, {revision:1,savedAt:1,bytes:[1]}]) expect(browserRecoverySelectionV1("previous",value)).toBeNull();
});

it("agrees with the neutral stored selection cases",()=>{
 for(const row of cases){
  const value=row.version===null?null:{...row.version,bytes:Array.isArray(row.version.bytes)?Uint8Array.from(row.version.bytes):row.version.bytes};
  const selection=browserRecoverySelectionV1(row.kind as "previous"|"proven",value);
  expect(selection!==null).toBe(row.accepted);
  if(selection&&value){expect(selection.kind).toBe(row.kind);expect(selection.revision).toBe(value.revision);expect(selection.savedAt).toBe(value.savedAt);expect(selection.bytes).toBe(value.bytes);}
 }
});

it("canceling startup returns to the library without reporting a stalled drawing",async()=>{
 const held=new Map<string,symbol>(),locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>{if(held.has(name))return run(null);const token=Symbol();held.set(name,token);try{return await run({name,mode:"exclusive"});}finally{if(held.get(name)===token)held.delete(name);}}};
 vi.stubGlobal("navigator",{...navigator,locks});const scheduled=new Map<number,()=>void>(),native=globalThis.setTimeout;vi.spyOn(globalThis,"setTimeout").mockImplementation(((run:()=>void,delay?:number,...args:unknown[])=>{if(delay===4000||delay===20000){scheduled.set(delay,run);return delay as never;}return native(run,delay,...args) as never;}) as typeof setTimeout);
 const memory=memoryRecordStoreV1();records.current=memory;const store=await createBrowserStoreV1(memory),library=browserLibraryV1(store,{get:async()=>undefined,pin:async()=>{},hold:async()=>[],acknowledge:async()=>({released:0,retained:0})},()=>"source",locks as never);
 const archive=(value:number)=>encodeDocumentArchiveBytes({parent_pack:[value],parent_spr:[1],members:[]} as never),prior=archive(1),latest=archive(2);await library.create("Drawing","s.draw");
 await withActiveBrowserCustodyV1(store,locks as never,"source",scope=>store.write("source",prior,null,{custody:scope.custody}));expect(await store.prove("source",prior)).toBe(true);await withActiveBrowserCustodyV1(store,locks as never,"source",scope=>store.write("source",latest,1,{custody:scope.custody}));
 const before=await store.read("source"),entered=Promise.withResolvers<void>(),destroy=vi.fn(async()=>{}),shell=documentsForShellV1({}),app={id:"s.test.drawing@1/core#editor",role:"editor",io:{artifactSchema:"s.draw"}},handle={pluginId:"test",createApp:async()=>1,destroyApp:destroy,loadAppDocumentArchive:async(_id:number,_archive:unknown,signal:AbortSignal)=>{entered.resolve();await new Promise<void>((_,reject)=>signal.addEventListener("abort",()=>reject(signal.reason),{once:true}));},readAppDocumentArchive:async()=>({})};
 shell.documentLibraryViewV1.bind({activeKey:()=>null,primaryApp:()=>app,programs:()=>[]} as never);
 const startup=shell.shellBrowserStartupV1(true,handle as never,app as never,[app as never],"en");await entered.promise;scheduled.get(4000)!();fireEvent.click(screen.getByRole("button",{name:"Cancel"}));expect(await startup).toBeNull();
 render(<shell.ShellDocumentLibraryV1 locale="en"/>);expect(screen.queryByRole("button",{name:"Open the previous copy"})).toBeNull();expect(await store.read("source")).toEqual(before);expect(destroy).toHaveBeenCalledOnce();
});
