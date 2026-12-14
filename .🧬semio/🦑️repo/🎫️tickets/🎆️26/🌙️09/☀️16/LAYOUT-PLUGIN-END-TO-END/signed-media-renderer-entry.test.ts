import {expect, mock, test} from "bun:test";
import {decodeBackboneWorkerRequest,encodeBackboneWorkerResponse} from "@semio-tech/framework/backbone";
const root=`${process.cwd()}/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`;
const loan={operationId:"0000000000000001",generation:"0000000000000002",instanceId:0,documentId:"d",baseRevision:"a".repeat(64)};
const unused=()=>{throw Error("unexpected unrelated host effect");};
for(const [path,exports] of [
 ["🏛️ShellHost/🪟️spawned-program/🟦️.ts",{programHistoryKeyV1:unused}],
 ["🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts",{documentTransferNoticeCodeV1:unused,documentLoadCancelledV1:unused}],
 ["🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts",{FileOpenSizeRefusalV1:class extends Error{},readSelectedFilesBoundedV1:unused,requestFileOpen:unused,requestFileSelectionV1:unused}],
 ["🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts",{ownedEffectInvocationV1:unused}],
 ["🛠️ShellHelpers/🔩️plumbing/🟦️.ts",{programHistoryProjectionsWithLoadV1:unused}],
 ["🛠️ShellHelpers/🎞️media-import/🟦️.ts",{importOpenedFilesV1:unused}],
 ["🛠️ShellHelpers/🏷️labels/🟦️.tsx",{resolveManifestLabel:unused}],
 ["🏛️ShellHost/⏳️document-load-gate/🟦️.ts",{documentLoadRunningV1:unused,noteDocumentLoadEndV1:unused}],
 ["🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts",{exampleRestoredAfterUnappliedLoadV1:unused}],
 ["🏛️ShellHost/⚡️host-effects/🎟️selected-file-operations/🟦️.ts",{selectedFileDispatchV1:unused,selectedFileReplacementV1:unused}],
] as const)mock.module(`${root}/${path}`,()=>exports);
mock.module(`${root}/🔌️PluginRuntime/🟦️.tsx`,()=>({coerceWireBytes:()=>{throw Error("unexpected archive");}}));
mock.module(`${root}/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-pick.ts`,()=>({pickOriginalMedia:async(request:any,exchange:any,_select:any,current:any)=>{expect(current()).toBe(true);expect(request.loan).toEqual(loan);await exchange.cross({kind:"begin",loan,name:"a.png",mediaType:"image/png",byteLength:1},undefined,()=>true);return "completed";}}));
const {applyRequestFileOpenEffect}=await import(`${root}/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`);
test("signed file-open effect uses the captured actor loan and real worker exchange",async()=>{
 const listeners=new Set<(e:any)=>void>(),sent:string[]=[];const worker={addEventListener:(kind:string,f:any)=>{if(kind==="message")listeners.add(f);},removeEventListener:(kind:string,f:any)=>{if(kind==="message")listeners.delete(f);},postMessage:(message:any)=>{const request=decodeBackboneWorkerRequest(message.wire);sent.push(request.kind);if(request.kind!=="signed-original-media-open"&&request.kind!=="signed-original-media-cross")throw Error("wrong request");expect(request.issued.loan).toEqual(loan);const reply={kind:"signed-original-media-reply",spaceId:"s",documentId:"d",clientInstanceId:"c",requestId:request.requestId,status:request.kind==="signed-original-media-open"?"opened":"accepted",mutationCount:0,hostEffects:[],historyPatches:[]};queueMicrotask(()=>{for(const receive of listeners)receive({data:{wire:encodeBackboneWorkerResponse(reply as any)}});});}};
 const actor={retained:{scope:{spaceId:"s",documentId:"d"}},entry:{clientInstanceId:"c"},current:()=>true},signedOwner={},effectOwner={browserActor:{},inputSeq:4},published:any[]=[];
 const core={directBrowserActorForSession:()=>actor,captureBrowserActorEffectOwner:()=>signedOwner,ensureBackboneWorker:()=>worker,isCurrentEffectOwner:(o:any)=>o===signedOwner,publishBrowserActorResult:async(...args:any[])=>{published.push(args);return "applied";},documentTransferRef:{current:{trackDocumentTransfer:()=>{throw Error("unexpected picker");}}}};
 await applyRequestFileOpenEffect({loadedPlugins:[],isCurrentEffectOwner:()=>true,resolvedTargetViewState:()=>({}),effect:{requestFileOpen:{args:{originalMedia:{loan,kind:1,maximumFileBytes:8192}},multiple:false}},baseSession:{pluginId:"p",instanceId:7},core,applyDeferredResponse:()=>{},effectOwner,selectedFileOperations:{}} as any);
 expect(sent).toEqual(["signed-original-media-open","signed-original-media-cross"]);expect(published).toHaveLength(1);expect(published[0][0]).toBe(actor);expect(published[0][2]).toBe(signedOwner);
});
test("foreign instance loan cannot reach the signed worker",async()=>{
 let workers=0;const actor={retained:{scope:{spaceId:"s",documentId:"d"}},entry:{clientInstanceId:"c"},current:()=>true};const core={directBrowserActorForSession:()=>actor,ensureBackboneWorker:()=>{workers++;throw Error("unexpected worker");}};
 await expect(applyRequestFileOpenEffect({loadedPlugins:[],isCurrentEffectOwner:()=>true,resolvedTargetViewState:()=>({}),effect:{requestFileOpen:{args:{originalMedia:{loan:{...loan,instanceId:1},kind:1,maximumFileBytes:8192}},multiple:false}},baseSession:{pluginId:"p",instanceId:7},core,applyDeferredResponse:()=>{},effectOwner:{browserActor:{},inputSeq:4},selectedFileOperations:{}} as any)).rejects.toThrow("original-media.invalid-issued-request");expect(workers).toBe(0);
});
