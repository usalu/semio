import * as React from "react";
import {createRoot} from "react-dom/client";
import {documentsForShellV1} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import {createBrowserStoreV1} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import {openIndexedRecordStoreV1} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";
import {browserLibraryV1} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import {withActiveBrowserCustodyV1} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🔒️custody/🧱️active/🟦️.ts";
import {encodeDocumentArchiveBytes} from "../../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts";

const report=document.querySelector<HTMLOutputElement>("#result")!;
const update=(value:unknown)=>{report.value=JSON.stringify(value);report.textContent=report.value};
try{
 const records=await openIndexedRecordStoreV1(),store=await createBrowserStoreV1(records),locks=navigator.locks;
 const blobs={get:async()=>undefined,pin:async()=>{},hold:async()=>[],acknowledge:async()=>({released:0,retained:0})};
 const library=browserLibraryV1(store,blobs,()=>"cancel-source",locks),archive=(value:number)=>encodeDocumentArchiveBytes({parent_pack:Uint8Array.of(value),parent_spr:Uint8Array.of(1),members:[]});
 const id=await library.create("Cancel source","s.draw"),prior=archive(1),latest=archive(2);
 await withActiveBrowserCustodyV1(store,locks,id,scope=>store.write(id,prior,null,{custody:scope.custody}));
 if(!await store.prove(id,prior))throw Error("prior checkpoint not proven");
 await withActiveBrowserCustodyV1(store,locks,id,scope=>store.write(id,latest,1,{custody:scope.custody}));
 const before=await store.read(id),proven=await store.proven(id);if(!before||!proven||proven.revision!==1||before.revision!==2)throw Error("unexpected seeded versions");
 const shell=documentsForShellV1({}),app={id:"s.test.drawing@1/core#editor",role:"editor",io:{artifactSchema:"s.draw"}};let destroyed=0,aborted=false;
 const handle={pluginId:"test",createApp:async()=>1,destroyApp:async()=>{destroyed++},readAppDocumentArchive:async()=>({}),loadAppDocumentArchive:async(_id:number,_archive:unknown,signal:AbortSignal)=>{document.documentElement.dataset.cancelHarness="loading";await new Promise<void>((_,reject)=>{const stop=()=>{aborted=true;reject(signal.reason)};if(signal.aborted)stop();else signal.addEventListener("abort",stop,{once:true})})}};
 shell.documentLibraryViewV1.bind({activeKey:()=>null,primaryApp:()=>app,programs:()=>[]} as never);
 const startup=shell.shellBrowserStartupV1(true,handle as never,app as never,[app as never],"en");
 const opened=await startup,after=await store.read(id),kept=await store.proven(id),view=shell.documentLibraryViewV1.snapshot();
 createRoot(document.querySelector("#app")!).render(<shell.ShellDocumentLibraryV1 locale="en"/>);
 update({opened:opened!==null,aborted,destroyed,source:{beforeRevision:before.revision,afterRevision:after?.revision,beforeSavedAt:before.savedAt,afterSavedAt:after?.savedAt,beforeBytes:Array.from(before.bytes),afterBytes:after?Array.from(after.bytes):null,provenBeforeRevision:proven.revision,provenRevision:kept?.revision,provenBeforeSavedAt:proven.savedAt,provenSavedAt:kept?.savedAt,provenBeforeBytes:Array.from(proven.bytes),provenBytes:kept?Array.from(kept.bytes):null},stalled:view.stalled??null});
 document.documentElement.dataset.cancelHarness="settled";
}catch(error){update({error:String(error)});document.documentElement.dataset.cancelHarness="error"}
