import {cleanup,fireEvent,render,screen,waitFor} from "@testing-library/react";
import {afterEach,expect,it,vi} from "vitest";
import {createBrowserStoreV1,memoryRecordStoreV1} from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import {browserLibraryV1} from "../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import {withActiveBrowserCustodyV1} from "../../../../../../🏪️store/🌐️browser-store/🔒️custody/🧱️active/🟦️.ts";
import {encodeDocumentArchiveBytes} from "@semio-tech/framework/wire-contracts";
import {documentsForShellV1} from "../../🪝️shell/🟦️.tsx";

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
 const shell=documentsForShellV1({}),app={id:"s.test.drawing@1/core#editor",role:"editor",io:{artifactSchema:"s.draw"}},handle={pluginId:"test",createApp:async()=>1,destroyApp:async()=>{},loadAppDocumentArchive:async()=>{throw new Error("cannot open");},readAppDocumentArchive:async()=>({})};
 shell.documentLibraryViewV1.bind({activeKey:()=>null,primaryApp:()=>app,programs:()=>[]} as never);
 expect(await shell.shellBrowserStartupV1(true,handle as never,app as never,[app as never],"en")).toBeNull();
 render(<shell.ShellDocumentLibraryV1 locale="en"/>);const button=await screen.findByRole("button",{name:new RegExp(label)});fireEvent.click(button);
 await waitFor(async()=>expect((await store.list()).length).toBe(2));const copy=(await store.list()).find(row=>row.id!=="source")!;
 expect(Array.from((await store.read(copy.id))!.bytes)).toEqual(Array.from(versions[revision-1]!));expect(Array.from((await store.read("source"))!.bytes)).toEqual(Array.from(versions[2]!));
});


it("startup recovery cover opens the previous stored checkpoint",async()=>{
 const held=new Map<string,symbol>(),locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>{if(held.has(name))return run(null);const token=Symbol();held.set(name,token);try{return await run({name,mode:"exclusive"});}finally{if(held.get(name)===token)held.delete(name);}}};
 vi.stubGlobal("navigator",{...navigator,locks});vi.spyOn(console,"error").mockImplementation(()=>{});
 const scheduled=new Map<number,()=>void>(),native=globalThis.setTimeout;vi.spyOn(globalThis,"setTimeout").mockImplementation(((run:()=>void,delay?:number,...args:unknown[])=>{if(delay===4000||delay===20000){scheduled.set(delay,run);return delay as never;}return native(run,delay,...args) as never;}) as typeof setTimeout);
 const memory=memoryRecordStoreV1();records.current=memory;const store=await createBrowserStoreV1(memory),library=browserLibraryV1(store,{get:async()=>undefined,pin:async()=>{},hold:async()=>[],acknowledge:async()=>({released:0,retained:0})},()=>"source",locks as never);
 const archive=(value:number)=>encodeDocumentArchiveBytes({parent_pack:[value],parent_spr:[1],members:[]} as never),versions=[archive(1),archive(2),archive(3)];await library.create("Drawing","s.draw");
 for(let i=0;i<versions.length;i++){await withActiveBrowserCustodyV1(store,locks as never,"source",scope=>store.write("source",versions[i]!,i===0?null:i,{custody:scope.custody}));if(i===0)expect(await store.prove("source",versions[i]!)).toBe(true);}
 const loading=Promise.withResolvers<void>(),entered=Promise.withResolvers<void>(),shell=documentsForShellV1({}),app={id:"s.test.drawing@1/core#editor",role:"editor",io:{artifactSchema:"s.draw"}},handle={pluginId:"test",createApp:async()=>1,destroyApp:async()=>{},loadAppDocumentArchive:async()=>{entered.resolve();await loading.promise;},readAppDocumentArchive:async()=>({})};
 const startup=shell.shellBrowserStartupV1(true,handle as never,app as never,[app as never],"en");await entered.promise;
 try{scheduled.get(4000)!();scheduled.get(20000)!();fireEvent.click(screen.getByRole("button",{name:"Open the previous copy"}));
  await waitFor(async()=>expect((await store.list()).length).toBe(2));const copy=(await store.list()).find(row=>row.id!=="source")!;expect(Array.from((await store.read(copy.id))!.bytes)).toEqual(Array.from(versions[1]!));
 }finally{loading.reject(new Error("test finished"));await startup;}
});
