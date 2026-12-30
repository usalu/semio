import { expect, test, vi } from "vitest";
import { applyRequestFileOpenEffect } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts";
import { createSessionWorkLedgerV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️surface-switch/🟦️.ts";
const state=vi.hoisted(()=>({}));
vi.mock("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts",()=>({requestFileSelectionV1:async()=>[{name:"mesh.obj",size:5}],readSelectedFilesBoundedV1:async()=>[{name:"mesh.obj",contents:"mesh"}],requestFileOpen:vi.fn(),fileChooserAllowedV1:()=>true,FileOpenSizeRefusalV1:class extends Error{}}));
vi.mock("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts",()=>({makeEffectDispatchOne:(_plugin:unknown,session:unknown,sink:(response:unknown,session:unknown)=>Promise<void>)=>async()=>sink({output:{operationId:"42",generation:"7"}},session),ownedEffectInvocationV1:vi.fn()}));
vi.mock("@semio-tech/framework/wire-contracts",()=>({encodeDocumentArchiveBytes:(x:Uint8Array)=>x}));
test("an admitted model import is not called failed while still running",async()=>{
 const notices:string[]=[];let finish!:()=>void;
 const terminal=new Promise(resolve=>{finish=()=>resolve({});});
 const handle={pluginId:"lowpoly",readAppDocumentArchive:async()=>new Uint8Array([1]),subscribeOperationCompletions:()=>()=>{},subscribeOperationTerminals:()=>()=>{}};
 const session={pluginId:"lowpoly",instanceId:7,app:{id:"lowpoly",actions:[],commands:[],windowKinds:[]},viewState:{windowId:"model"}};
 const owner={inputSeq:3,plugin:handle,session};
 const core={sessionWorkRef:{current:createSessionWorkLedgerV1()},openDocumentSessionsRef:{current:new Map()},operationRevealDelay:1,onActionRef:{current:vi.fn()},awaitOperationSettle:()=>terminal,documentTransferRef:{current:{trackDocumentTransfer:()=>({signal:new AbortController().signal,progress:vi.fn(),finish:vi.fn()}),notifyDocumentTransfer:(name:string)=>notices.push(name)}}};
 await applyRequestFileOpenEffect({loadedPlugins:[{handle}],isCurrentEffectOwner:()=>true,resolvedTargetViewState:()=>session.viewState,effect:{requestFileOpen:{accept:".obj",readAs:"dataUrl",importAction:"importMeshFile",multiple:false,maxFileBytes:1024}},baseSession:session,core,applyDeferredResponse:async()=>{},effectOwner:owner} as never);
 expect(notices).not.toContain("import-failed");
 finish();
});
