import { File as NodeFile } from "node:buffer";
import { writeZip } from "../../../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/🟦️.ts";
import { browserBlobStore } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { ownedEffectInvocationV1 } from "../../../../🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts";
import { parseByteFileUrl, readByteFile } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import {afterEach,expect,test,vi} from "vitest";
import fixture from "./🔣️.json";
import {operationTasksV1} from "../../../../🧵️TaskManager/🟦️.tsx";
import {applyRequestFileOpenEffect} from "../🟦️.ts";
import { IMPORT_ANSWER_GRACE_MS, noteImportEffectV1, watchHostAnswersV1 } from "../🛬️import-outcome/🟦️.ts";
import {createSessionWorkLedgerV1} from "../../../🔀️surface-switch/🟦️.ts";
import {SemioFaultError} from "@semio-tech/framework";
import {syncShellLabelLocale} from "../../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import {droppedFileImportEffectV1} from "../../../../🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";
import {cancelOperationTaskV1,operationTasksSnapshotV1} from "../../../🏁️operation-settle/🧵️tasks/🟦️.ts";
import { getEventListeners } from "node:events";

const pendingPicture = vi.hoisted(() => vi.fn());
vi.mock("../../../../🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx", () => ({ showPendingImportV1: pendingPicture }));

const mocks=vi.hoisted(()=>({allowed:vi.fn(()=>true),response:{output:{operationId:"42",generation:"7"}},selection:vi.fn(),read:vi.fn(),dispatch:vi.fn(),gate:vi.fn(async()=>{})}));
vi.mock("../../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts",()=>({requestFileSelectionV1:mocks.selection,readSelectedFilesBoundedV1:mocks.read,requestFileOpen:vi.fn(),fileChooserAllowedV1:mocks.allowed,FileOpenSizeRefusalV1:class extends Error{}}));
vi.mock("../../../../🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts",()=>({makeEffectDispatchOne:(_plugin:unknown,session:unknown,sink:(response:unknown,session:unknown)=>Promise<void>)=>async(action:string,args:unknown)=>{mocks.dispatch(action,args);await mocks.gate();await sink(mocks.response,session);},ownedEffectInvocationV1:vi.fn()}));
vi.mock("../../../../🔌️PluginRuntime/🟦️.tsx",()=>({coerceWireBytes:vi.fn()}));

afterEach(()=>{vi.useRealTimers();vi.clearAllMocks();mocks.gate.mockReset();mocks.dispatch.mockReset();mocks.allowed.mockReturnValue(true);syncShellLabelLocale("en");mocks.gate.mockResolvedValue(undefined);});

test("bounded chooser keeps its admitted native task until its exact completion",async()=>{
  vi.useFakeTimers();
  mocks.response={output:{operationId:fixture.operationId,generation:fixture.generation}};
  mocks.selection.mockResolvedValue([{name:fixture.fileName}]);mocks.read.mockResolvedValue([{name:fixture.fileName,contents:fixture.payload}]);
  const listeners=new Set<(result:{instanceId:number;operation:bigint;generation?:bigint})=>void>();
  const subscribe=vi.fn((_instance:number,listener:(result:{instanceId:number;operation:bigint;generation?:bigint})=>void)=>{listeners.add(listener);return()=>listeners.delete(listener);});
  const onAction=vi.fn(async()=>({kind:"applied"})),finish=vi.fn(),sink=vi.fn(async()=>{}),source={controllerId:"raster",windowId:fixture.windowId},effectOwner={inputSeq:3,source};
  const session={pluginId:fixture.pluginId,instanceId:fixture.instanceId,app:{id:"raster",actions:[],windowKinds:[]},viewState:{windowId:fixture.windowId}};
  let nativeTerminal: ((token:{receiver:number;operation:bigint;generation:bigint;sequence:number;attempt:number})=>void)|undefined;
  const handle={pluginId:fixture.pluginId,subscribeOperationCompletions:subscribe,subscribeOperationTerminals:vi.fn((_instance:number,listener:typeof nativeTerminal)=>{nativeTerminal=listener;return()=>{nativeTerminal=undefined;};})};
  const awaitOperationSettle=vi.fn(()=>new Promise(()=>{}));
  Object.assign(effectOwner,{plugin:handle,session});
  const core={sessionWorkRef:{current:createSessionWorkLedgerV1()},openDocumentSessionsRef:{current:new Map()},operationRevealDelay:1,onActionRef:{current:onAction},awaitOperationSettle,documentTransferRef:{current:{trackDocumentTransfer:()=>({signal:new AbortController().signal,progress:vi.fn(),finish}),notifyDocumentTransfer:vi.fn()}}};
  await applyRequestFileOpenEffect({loadedPlugins:[{handle}],isCurrentEffectOwner:()=>true,resolvedTargetViewState:()=>session.viewState,effect:{requestFileOpen:{accept:"image/png",readAs:"dataUrl",importAction:"importPngFile",multiple:false,maxFileBytes:1024}},baseSession:session,core,applyDeferredResponse:sink,effectOwner} as never);
  expect(finish).toHaveBeenCalledOnce();expect(subscribe).toHaveBeenCalledOnce();expect(mocks.dispatch).toHaveBeenCalledWith("importPngFile",expect.objectContaining({name:fixture.fileName,payload:fixture.payload}));
  await vi.advanceTimersByTimeAsync(2);
  const task=operationTasksSnapshotV1().find(row=>row.owner===fixture.pluginId);expect(task).toBeDefined();expect(task!.title).toContain(fixture.fileName);expect(operationTasksV1([task!])).toMatchObject([{id:task!.id,lane:"operation",title:task!.title,state:"running"}]);
  for(const listener of listeners)listener({instanceId:fixture.instanceId,operation:BigInt(fixture.operationId)+1n});
  expect(operationTasksSnapshotV1().some(row=>row.id===task!.id)).toBe(true);
  expect(cancelOperationTaskV1(task!.id)).toBe(true);await Promise.resolve();
  expect(onAction).toHaveBeenCalledWith(expect.objectContaining({action:"cancelTypedOperation",args:expect.objectContaining({operationId:fixture.operationHex,generation:fixture.generationHex})}),source,false,undefined,effectOwner);
  nativeTerminal?.({receiver:fixture.instanceId,operation:BigInt(fixture.operationId),generation:BigInt(fixture.generation)+1n,sequence:0,attempt:1});
  expect(operationTasksSnapshotV1().some(row=>row.id===task!.id)).toBe(true);
  nativeTerminal?.({receiver:fixture.instanceId,operation:BigInt(fixture.operationId),generation:BigInt(fixture.generation),sequence:0,attempt:1});
  expect(operationTasksSnapshotV1().some(row=>row.id===task!.id)).toBe(false);
});


for(const scenario of ["abort before admission","settlement before task reveal","terminal before admission"] as const)test(scenario,async()=>{
  vi.useFakeTimers();mocks.response={output:{operationId:fixture.operationId,generation:fixture.generation}};
  mocks.selection.mockResolvedValue([{name:fixture.fileName}]);mocks.read.mockResolvedValue([{name:fixture.fileName,contents:fixture.payload}]);
  let release!:()=>void;const admission=new Promise<void>(resolve=>{release=resolve;});
  if(scenario==="abort before admission")mocks.gate.mockReturnValueOnce(admission);
  const abort=new AbortController(),onAction=vi.fn(async()=>({kind:"applied"})),finish=vi.fn(),unsubscribe=vi.fn(),sink=vi.fn(async()=>{});
  const source={controllerId:"raster",windowId:fixture.windowId},effectOwner={inputSeq:3,source};
  const session={pluginId:fixture.pluginId,instanceId:fixture.instanceId,app:{id:"raster",controllerId:"raster",actions:[],windowKinds:[]},viewState:{windowId:fixture.windowId}};
  let terminal:((result:{instanceId:number;operation:bigint})=>void)|undefined;
  let nativeTerminal: ((token:{receiver:number;operation:bigint;generation:bigint;sequence:number;attempt:number})=>void)|undefined;
  const handle={pluginId:fixture.pluginId,subscribeOperationCompletions:vi.fn((_instance:number,listener:typeof terminal)=>{terminal=listener;return unsubscribe;}),subscribeOperationTerminals:vi.fn((_instance:number,listener:typeof nativeTerminal)=>{nativeTerminal=listener;return()=>{};})};
  if(scenario==="terminal before admission")mocks.gate.mockImplementationOnce(async()=>{nativeTerminal?.({receiver:fixture.instanceId,operation:BigInt(fixture.operationId),generation:BigInt(fixture.generation),sequence:0,attempt:1});});
  if(scenario==="settlement before task reveal")mocks.gate.mockImplementationOnce(async()=>{terminal?.({instanceId:fixture.instanceId,operation:BigInt(fixture.operationId)});});
  const settled=scenario==="settlement before task reveal"?Promise.resolve({instanceId:fixture.instanceId,operation:BigInt(fixture.operationId)}):new Promise(()=>{});
  Object.assign(effectOwner,{plugin:handle,session});
  const core={sessionWorkRef:{current:createSessionWorkLedgerV1()},openDocumentSessionsRef:{current:new Map()},operationRevealDelay:1,onActionRef:{current:onAction},awaitOperationSettle:()=>settled,documentTransferRef:{current:{trackDocumentTransfer:()=>({signal:abort.signal,progress:vi.fn(),finish}),notifyDocumentTransfer:vi.fn()}}};
  const result=applyRequestFileOpenEffect({loadedPlugins:[{handle}],isCurrentEffectOwner:()=>true,resolvedTargetViewState:()=>session.viewState,effect:{requestFileOpen:{accept:"image/png",readAs:"dataUrl",importAction:"importPngFile",multiple:false,maxFileBytes:1024}},baseSession:session,core,applyDeferredResponse:sink,effectOwner} as never);
  if(scenario==="abort before admission"){
    for(let i=0;i<10&&!mocks.dispatch.mock.calls.length;i++)await Promise.resolve();
    expect(mocks.dispatch).toHaveBeenCalled();abort.abort();release();
  }
  await result;await Promise.resolve();await vi.advanceTimersByTimeAsync(2);
  expect(finish).toHaveBeenCalledOnce();
  if(scenario==="abort before admission"){
    expect(onAction).toHaveBeenCalledWith(expect.objectContaining({action:"cancelTypedOperation",args:{operationId:fixture.operationHex,generation:fixture.generationHex}}),source,false,undefined,effectOwner);
    expect(operationTasksSnapshotV1().some(row=>row.owner===fixture.pluginId&&row.cancelling)).toBe(true);
    terminal?.({instanceId:fixture.instanceId,operation:BigInt(fixture.operationId)});
  }else{
    expect(unsubscribe).toHaveBeenCalledOnce();expect(operationTasksSnapshotV1().some(row=>row.owner===fixture.pluginId)).toBe(false);expect(onAction).not.toHaveBeenCalled();
  }
});

test("an admitted import forwards cancellation until settlement and releases its listener", async () => {
  mocks.response={output:{operationId:fixture.operationId,generation:fixture.generation}};
  mocks.selection.mockResolvedValue([{name:fixture.fileName}]);mocks.read.mockResolvedValue([{name:fixture.fileName,contents:fixture.payload}]);
  const abort=new AbortController(),onAction=vi.fn(async()=>({kind:"applied"}));
  let settle!:(value:unknown)=>void, signal!:AbortSignal;
  const session={pluginId:fixture.pluginId,instanceId:fixture.instanceId,app:{id:"raster",controllerId:"raster",actions:[],windowKinds:[]},viewState:{windowId:fixture.windowId}};
  const handle={pluginId:fixture.pluginId,subscribeOperationCompletions:()=>()=>{},subscribeOperationTerminals:()=>()=>{}},effectOwner={inputSeq:3,source:null,plugin:handle,session};
  const core={sessionWorkRef:{current:createSessionWorkLedgerV1()},openDocumentSessionsRef:{current:new Map()},operationRevealDelay:1,onActionRef:{current:onAction},awaitOperationSettle:(_handle:unknown,_instance:number,_id:bigint,s:AbortSignal)=>{signal=s;return new Promise(resolve=>{settle=resolve;});},documentTransferRef:{current:{trackDocumentTransfer:()=>({signal:abort.signal,progress:()=>{},finish:()=>{}}),notifyDocumentTransfer:vi.fn()}}};
  await applyRequestFileOpenEffect({loadedPlugins:[{handle}],isCurrentEffectOwner:()=>true,resolvedTargetViewState:()=>session.viewState,effect:{requestFileOpen:{accept:"image/png",readAs:"dataUrl",importAction:"importPngFile",multiple:false,maxFileBytes:1024}},baseSession:session,core,applyDeferredResponse:async()=>{},effectOwner,selectedFileOperations:{},uiTerminologyRef:{current:"native"},showTransientNoticeRef:{current:vi.fn()}} as never);
  await vi.waitFor(()=>expect(settle).toBeDefined());
  expect(getEventListeners(signal,"abort")).toHaveLength(1);
  abort.abort();
  expect(onAction).toHaveBeenCalledWith(expect.objectContaining({action:"cancelTypedOperation",args:{operationId:fixture.operationHex,generation:fixture.generationHex}}),undefined,false,undefined,effectOwner);
  settle({instanceId:fixture.instanceId,operation:BigInt(fixture.operationId)});
  await vi.waitFor(()=>expect(getEventListeners(signal,"abort")).toHaveLength(0));
});

test("signed chooser stops at its first refused import chunk and tells the program's refusal", async () => {
  const file = { name: fixture.fileName };
  mocks.selection.mockResolvedValue([file]);
  const contents = "data:image/png;base64," + "A".repeat(fixture.signedRefusal.encodedCharacters);
  mocks.read.mockResolvedValue([{ ...file, contents }]);
  const actor = {};
  const dispatchDirectBrowserActorCommand = vi.fn(async () => ({ outcome: "rejected", reason: fixture.signedRefusal.reason }));
  const notifyDocumentTransfer = vi.fn();
  const showTransientNotice = vi.fn();
  const finish = vi.fn();
  const handle = { pluginId: fixture.pluginId };
  const session = { pluginId: fixture.pluginId, instanceId: fixture.instanceId, app: { id: "raster", actions: [], windowKinds: [] }, viewState: { windowId: fixture.windowId } };
  const effectOwner = { browserActor: {}, inputSeq: 3 };
  const core = {
    directBrowserActorForSession: () => actor,
    dispatchDirectBrowserActorCommand,
    documentTransferRef: {
      current: {
        trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress: vi.fn(), finish }),
        notifyDocumentTransfer,
      },
    },
  };
  await applyRequestFileOpenEffect({
    loadedPlugins: [{ handle }], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState,
    effect: { requestFileOpen: { accept: "image/png", readAs: "dataUrl", importAction: "importPngFile", multiple: false, maxFileBytes: 128_000 } },
    baseSession: session, core, applyDeferredResponse: vi.fn(), effectOwner,
    uiTerminologyRef: { current: "native" }, showTransientNoticeRef: { current: showTransientNotice },
  } as never);
  expect(dispatchDirectBrowserActorCommand).toHaveBeenCalledOnce();
  expect(notifyDocumentTransfer).not.toHaveBeenCalled();
  expect(showTransientNotice).toHaveBeenCalledOnce();
  expect(showTransientNotice).toHaveBeenCalledWith(expect.stringContaining("raster.import-invalid"), "error", "raster.import-invalid");
  expect(finish).toHaveBeenCalledOnce();
});

test("a dropped file is read under the port's limit and imported without opening a picker", async () => {
  mocks.read.mockResolvedValue([{ name: "chair.glb", contents: "data:model" }]);
  const file = new File(["x"], "chair.glb"), finish = vi.fn(), effectOwner = { inputSeq: 3 };
  const handle = { pluginId: "studio", subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {} };
  const session = { pluginId: "studio", instanceId: 1, app: { id: "studio", actions: [], windowKinds: [] }, viewState: { windowId: "scene" } };
  Object.assign(effectOwner, { plugin: handle, session });
  mocks.response = {} as never;
  const core = { sessionWorkRef: { current: createSessionWorkLedgerV1() }, openDocumentSessionsRef: { current: new Map() }, documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress: vi.fn(), finish }), notifyDocumentTransfer: vi.fn() } } };
  const effect = droppedFileImportEffectV1({ action: "importModel", accept: [".glb"], maximumBytes: 1024 }, [file]);
  await applyRequestFileOpenEffect({ loadedPlugins: [{ handle }], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState, effect, baseSession: session, core, applyDeferredResponse: vi.fn(async () => {}), effectOwner } as never);
  expect(mocks.selection).not.toHaveBeenCalled();
  expect(mocks.read).toHaveBeenCalledWith([file], "dataUrl", 1024, expect.anything());
  expect(mocks.dispatch).toHaveBeenCalledWith("importModel", expect.objectContaining({ name: "chair.glb", payload: "data:model" }));
  expect(finish).toHaveBeenCalledOnce();
});

function pickedImport(dispatch: () => Promise<void>) {
  const row = fixture.refusedImport, notices = vi.fn(), transfers = vi.fn();
  mocks.selection.mockResolvedValue([{ name: row.fileName }]); mocks.read.mockResolvedValue([{ name: row.fileName, contents: "{" }]);
  mocks.response = {} as never; mocks.gate.mockImplementation(dispatch);
  const handle = { pluginId: "p", subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {} };
  const session = { pluginId: "p", instanceId: 1, app: { id: "a", actions: [], windowKinds: [], faultNotices: row.faultNotices }, viewState: { windowId: "w" } };
  const effectOwner = { inputSeq: 3, plugin: handle, session };
  const core = { sessionWorkRef: { current: createSessionWorkLedgerV1() }, openDocumentSessionsRef: { current: new Map() }, documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress: vi.fn(), finish: vi.fn() }), notifyDocumentTransfer: transfers } } };
  const run = () => applyRequestFileOpenEffect({ loadedPlugins: [{ handle }], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState, effect: { requestFileOpen: { accept: ".json", readAs: "text", importAction: "importMediaFile", multiple: false, maxFileBytes: 1024 } }, baseSession: session, core, applyDeferredResponse: vi.fn(async () => {}), effectOwner, uiTerminologyRef: { current: row.terminology }, showTransientNoticeRef: { current: notices } } as never);
  return { run, notices, transfers };
}

for (const locale of ["en", "de"] as const) {
  test(`a refusal within the dispatching call is told once, in the program's words (${locale})`, async () => {
    syncShellLabelLocale(locale);
    const row = fixture.refusedImport, expected = row.expected[locale];
    const picked = pickedImport(async () => { throw new SemioFaultError(row.refusal as never); });
    await picked.run();
    expect(picked.notices.mock.calls).toEqual([[expected.text, expected.kind, expected.code]]);
    expect(picked.transfers).not.toHaveBeenCalled();
  });

  test(`a refusal after the call returned leaves the telling to the operation fault path (${locale})`, async () => {
    syncShellLabelLocale(locale);
    const picked = pickedImport(async () => {});
    await picked.run();
    expect(picked.notices).not.toHaveBeenCalled();
    expect(picked.transfers).not.toHaveBeenCalled();
  });

  for (const fault of fixture.refusedImport.transferFaults) test(`${fault.id} stays a transfer fault (${locale})`, async () => {
    syncShellLabelLocale(locale);
    const picked = pickedImport(async () => { throw "origin" in fault ? new SemioFaultError({ ...fixture.refusedImport.refusal, origin: fault.origin, code: fault.code, message: fault.message } as never) : new Error(fault.message); });
    await picked.run();
    expect(picked.transfers.mock.calls).toEqual([["import-failed", fixture.refusedImport.fileName, "error"]]);
    expect(picked.notices).not.toHaveBeenCalled();
  });
}

test("a blocked file chooser ends with a notice whose retry opens it", async () => {
  mocks.allowed.mockReturnValue(false);
  const picked = pickedImport(async () => {});
  await picked.run();
  expect(mocks.selection).not.toHaveBeenCalled();
  expect(picked.transfers).toHaveBeenCalledOnce();
  const [notice, , kind, detail] = picked.transfers.mock.calls[0]!;
  expect([notice, kind]).toEqual(["file-chooser-blocked", "warning"]);
  mocks.allowed.mockReturnValue(true);
  detail.retry();
  expect(mocks.selection).toHaveBeenCalledOnce();
  await vi.waitFor(() => expect(mocks.dispatch).toHaveBeenCalledOnce());
});

test("imports take turns and an overtaken one runs again until it lands",async()=>{
  mocks.read.mockImplementation(async(files:{name:string}[])=>files.map(file=>({name:file.name,contents:fixture.payload})));
  const {files,runs,operations}=fixture.importTurns,settles=new Map<bigint,(value:unknown)=>void>(),notify=vi.fn(),order:string[]=[];
  let admissions=0;
  mocks.dispatch.mockImplementation((_action:string,args:{name:string})=>{order.push(args.name);mocks.response={output:{operationId:operations[admissions++]!,generation:fixture.generation}};});
  const session={pluginId:fixture.pluginId,instanceId:fixture.instanceId,app:{id:"raster",controllerId:"raster",actions:[],windowKinds:[]},viewState:{windowId:fixture.windowId}};
  const handle={pluginId:fixture.pluginId,subscribeOperationCompletions:()=>()=>{},subscribeOperationTerminals:()=>()=>{}},effectOwner={inputSeq:3,source:null,plugin:handle,session};
  const core={sessionWorkRef:{current:createSessionWorkLedgerV1()},openDocumentSessionsRef:{current:new Map()},operationRevealDelay:1,onActionRef:{current:vi.fn()},awaitOperationSettle:(_handle:unknown,_instance:number,operation:bigint)=>new Promise(resolve=>settles.set(operation,resolve)),documentTransferRef:{current:{trackDocumentTransfer:()=>({signal:new AbortController().signal,progress:()=>{},finish:()=>{}}),notifyDocumentTransfer:notify}}};
  const open=(name:string)=>{mocks.selection.mockResolvedValueOnce([{name}]);return applyRequestFileOpenEffect({loadedPlugins:[{handle}],isCurrentEffectOwner:()=>true,resolvedTargetViewState:()=>session.viewState,effect:{requestFileOpen:{accept:"image/png",readAs:"dataUrl",importAction:"importPngFile",multiple:false,maxFileBytes:1024}},baseSession:session,core,applyDeferredResponse:async()=>{},effectOwner,selectedFileOperations:{},uiTerminologyRef:{current:"native"},showTransientNoticeRef:{current:vi.fn()}} as never);};
  await open(files[0]!);
  const second=open(files[1]!);
  for(let run=0;run<runs.length;run+=1){
    await vi.waitFor(()=>expect(settles.has(BigInt(operations[run]!))).toBe(true));
    expect(order).toEqual(runs.slice(0,run+1).map(entry=>entry.file));
    settles.get(BigInt(operations[run]!))!({instanceId:fixture.instanceId,operation:BigInt(operations[run]!),...(runs[run]!.fault===null?{}:{fault:{fault:{code:runs[run]!.fault}}})});
  }
  await second;expect(order).toEqual(runs.map(entry=>entry.file));expect(notify).not.toHaveBeenCalled();
});

for(const testCase of fixture.importFeedback)test(`a stepped import reports its owner’s outcome (${testCase.id})`,async()=>{
  mocks.selection.mockResolvedValue([{name:fixture.fileName}]);mocks.read.mockResolvedValue([{name:fixture.fileName,contents:fixture.payload}]);
  mocks.response={output:{operationId:fixture.operationId,generation:fixture.generation}};
  let settle!:(value:unknown)=>void,byte=1;const notify=vi.fn(),reads=vi.fn(async()=>({parent_pack:Uint8Array.of(byte),parent_spr:Uint8Array.of(0),members:[]}));
  const session={pluginId:fixture.pluginId,instanceId:fixture.instanceId,app:{id:"raster",controllerId:"raster",actions:[],windowKinds:[]},viewState:{windowId:fixture.windowId}};
  const handle={pluginId:fixture.pluginId,readAppDocumentArchive:reads,loadAppDocumentArchive:vi.fn(),subscribeOperationCompletions:()=>()=>{},subscribeOperationTerminals:()=>()=>{}},effectOwner={inputSeq:3,source:null,plugin:handle,session};
  const core={sessionWorkRef:{current:createSessionWorkLedgerV1()},openDocumentSessionsRef:{current:new Map()},operationRevealDelay:1,onActionRef:{current:vi.fn()},awaitOperationSettle:()=>new Promise(resolve=>{settle=resolve;}),documentTransferRef:{current:{trackDocumentTransfer:()=>({signal:new AbortController().signal,progress:()=>{},finish:()=>{}}),notifyDocumentTransfer:notify}}};
  await applyRequestFileOpenEffect({loadedPlugins:[{handle}],isCurrentEffectOwner:()=>true,resolvedTargetViewState:()=>session.viewState,effect:{requestFileOpen:{accept:"image/png",readAs:"dataUrl",importAction:"importPngFile",multiple:false,maxFileBytes:1024}},baseSession:session,core,applyDeferredResponse:async()=>{},effectOwner,selectedFileOperations:{},uiTerminologyRef:{current:"native"},showTransientNoticeRef:{current:vi.fn()}} as never);
  await vi.waitFor(()=>expect(settle).toBeDefined());
  expect(notify).not.toHaveBeenCalled();
  if(testCase.changes)byte=2;
  settle({instanceId:fixture.instanceId,operation:BigInt(fixture.operationId),requestedEffects:testCase.effects});
  await vi.waitFor(()=>expect(reads).toHaveBeenCalledTimes(2));
  if (testCase.fallback) await vi.waitFor(() => expect(notify.mock.calls).toEqual([["import-failed",fixture.fileName,"error"]]), { timeout: IMPORT_ANSWER_GRACE_MS + 1_000 });
  else expect(notify).not.toHaveBeenCalled();
}, IMPORT_ANSWER_GRACE_MS + 2_000);

test("only a nonempty notification counts as import feedback", () => {
  const handle = {};
  const answers = watchHostAnswersV1(handle, fixture.instanceId);
  noteImportEffectV1(handle, fixture.instanceId, { notify: { message: "" } });
  expect(answers.told()).toBe(false);
  noteImportEffectV1(handle, fixture.instanceId, { notify: { message: "Could not import" } });
  expect(answers.told()).toBe(true);
});

test("a long import says so, can be cancelled and withdraws its notice when it ends",async()=>{
  mocks.selection.mockResolvedValue([{name:fixture.fileName}]);mocks.read.mockResolvedValue([{name:fixture.fileName,contents:fixture.payload}]);
  mocks.response={output:{operationId:fixture.operationId,generation:fixture.generation}};
  let settle!:(value:unknown)=>void;const notify=vi.fn(),release=vi.fn(),hold=vi.fn(()=>release),abort=new AbortController(),onAction=vi.fn(async()=>({kind:"applied"}));
  const session={pluginId:fixture.pluginId,instanceId:fixture.instanceId,app:{id:"raster",controllerId:"raster",actions:[],windowKinds:[]},viewState:{windowId:fixture.windowId}};
  const handle={pluginId:fixture.pluginId,subscribeOperationCompletions:()=>()=>{},subscribeOperationTerminals:()=>()=>{}},effectOwner={inputSeq:3,source:null,plugin:handle,session};
  const core={holdTransientNotice:hold,sessionWorkRef:{current:createSessionWorkLedgerV1()},openDocumentSessionsRef:{current:new Map()},operationRevealDelay:1,onActionRef:{current:onAction},awaitOperationSettle:()=>new Promise(resolve=>{settle=resolve;}),documentTransferRef:{current:{trackDocumentTransfer:()=>({signal:abort.signal,cancel:()=>abort.abort(),progress:()=>{},finish:()=>{}}),notifyDocumentTransfer:notify}}};
  await applyRequestFileOpenEffect({loadedPlugins:[{handle}],isCurrentEffectOwner:()=>true,resolvedTargetViewState:()=>session.viewState,effect:{requestFileOpen:{accept:"image/png",readAs:"dataUrl",importAction:"importPngFile",multiple:false,maxFileBytes:1024}},baseSession:session,core,applyDeferredResponse:async()=>{},effectOwner,selectedFileOperations:{},uiTerminologyRef:{current:"native"},showTransientNoticeRef:{current:vi.fn()}} as never);
  await vi.waitFor(()=>expect(hold).toHaveBeenCalledOnce());
  const [text,code,action]=hold.mock.calls[0] as unknown as [string,string,{label:string;run():void}];
  expect([text,code,action.label]).toEqual([`Importing “${fixture.fileName}”…`,"shell.documentTransfer.importing","Cancel"]);
  expect(release).not.toHaveBeenCalled();
  action.run();
  await vi.waitFor(()=>expect(onAction).toHaveBeenCalledWith(expect.objectContaining({action:"cancelTypedOperation"}),undefined,false,undefined,effectOwner));
  settle({instanceId:fixture.instanceId,operation:BigInt(fixture.operationId),fault:{fault:{code:"operation.cancelled"}}});
  await vi.waitFor(()=>expect(release).toHaveBeenCalledOnce());
  expect(notify.mock.calls).toEqual([["import-cancelled",fixture.fileName,"info"]]);
});

test("a cancelled import the program never answers is released and lets the next import run",async()=>{
  vi.useFakeTimers({shouldAdvanceTime:true});
  mocks.selection.mockResolvedValue([{name:fixture.fileName}]);mocks.read.mockResolvedValue([{name:fixture.fileName,contents:fixture.payload}]);
  mocks.response={output:{operationId:fixture.operationId,generation:fixture.generation}};
  let settle!:(value:unknown)=>void;const notify=vi.fn(),release=vi.fn(),hold=vi.fn(()=>release),abort=new AbortController(),onAction=vi.fn(async()=>({kind:"applied"}));
  const session={pluginId:fixture.pluginId,instanceId:fixture.instanceId,app:{id:"raster",controllerId:"raster",actions:[],windowKinds:[]},viewState:{windowId:fixture.windowId}};
  const handle={pluginId:fixture.pluginId,subscribeOperationCompletions:()=>()=>{},subscribeOperationTerminals:()=>()=>{}},effectOwner={inputSeq:3,source:null,plugin:handle,session};
  const core={holdTransientNotice:hold,sessionWorkRef:{current:createSessionWorkLedgerV1()},openDocumentSessionsRef:{current:new Map()},operationRevealDelay:1,onActionRef:{current:onAction},awaitOperationSettle:()=>new Promise(resolve=>{settle=resolve;}),documentTransferRef:{current:{trackDocumentTransfer:()=>({signal:abort.signal,cancel:()=>abort.abort(),progress:()=>{},finish:()=>{}}),notifyDocumentTransfer:notify}}};
  const open=()=>applyRequestFileOpenEffect({loadedPlugins:[{handle}],isCurrentEffectOwner:()=>true,resolvedTargetViewState:()=>session.viewState,effect:{requestFileOpen:{accept:"image/png",readAs:"dataUrl",importAction:"importPngFile",multiple:false,maxFileBytes:1024}},baseSession:session,core,applyDeferredResponse:async()=>{},effectOwner,selectedFileOperations:{},uiTerminologyRef:{current:"native"},showTransientNoticeRef:{current:vi.fn()}} as never);
  await open();
  await vi.waitFor(()=>expect(hold).toHaveBeenCalledOnce());
  const [text,code,action]=hold.mock.calls[0] as unknown as [string,string,{label:string;run():void}];
  expect([text,code,action.label]).toEqual([`Importing “${fixture.fileName}”…`,"shell.documentTransfer.importing","Cancel"]);
  expect(release).not.toHaveBeenCalled();
  action.run();
  await vi.waitFor(()=>expect(onAction).toHaveBeenCalledWith(expect.objectContaining({action:"cancelTypedOperation"}),undefined,false,undefined,effectOwner));
  await vi.advanceTimersByTimeAsync(5_000);
  await vi.waitFor(()=>expect(release).toHaveBeenCalledOnce());
  expect(notify.mock.calls).toEqual([["import-cancelled",fixture.fileName,"info"]]);
  const before=mocks.dispatch.mock.calls.length;
  await open();
  await vi.waitFor(()=>expect(mocks.dispatch.mock.calls.length).toBe(before+1));
  settle({instanceId:fixture.instanceId,operation:BigInt(fixture.operationId)});
  vi.useRealTimers();
});

test("can cancel the window-owned import while reading it", async () => {
  vi.useFakeTimers();
  const declaration = fixture.pendingRead;
  const file = new File([Uint8Array.from(declaration.bytes)], fixture.fileName, { type: "image/png" });
  const held = Promise.withResolvers<AbortSignal>();
  const finish = vi.fn(), notify = vi.fn(), drop = vi.fn();
  const task = new AbortController();
  const release = vi.fn(), hold = vi.fn((_text: string, _code: string, _action: { run(): void }) => release);
  pendingPicture.mockReturnValueOnce({ drop, sent: vi.fn(), ready: Promise.resolve(true) });
  mocks.selection.mockResolvedValueOnce([file]);
  mocks.read.mockImplementationOnce((_files, _readAs, _limit, { signal }: { signal: AbortSignal }) => {
    held.resolve(signal);
    return new Promise((_resolve, reject) => signal.addEventListener("abort", () => reject(signal.reason), { once: true }));
  });
  const handle = { pluginId: fixture.pluginId };
  const app = {
    id: "raster", controllerId: "raster", actions: [], windowKinds: [],
    commands: [{ id: declaration.action, args: [{ id: "pictureMaximumPixels", schema: { max: declaration.maximumPixels } }] }],
  };
  const session = { pluginId: fixture.pluginId, instanceId: fixture.instanceId, app, viewState: { windowId: fixture.windowId } };
  const core = {
    mobile: false, operationRevealDelay: 10, holdTransientNotice: hold, scope: { rootRef: {} },
    documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: task.signal, progress: vi.fn(), finish }), notifyDocumentTransfer: notify } },
  };
  const result = applyRequestFileOpenEffect({
    originWindow: fixture.windowId, loadedPlugins: [{ handle }], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState,
    effect: { requestFileOpen: { accept: "image/png", readAs: "dataUrl", importAction: declaration.action, multiple: false, maxFileBytes: declaration.maximumBytes } },
    baseSession: session, core, applyDeferredResponse: vi.fn(), effectOwner: { inputSeq: 3, source: null, plugin: handle, session },
  } as never);
  const reading = await held.promise;
  expect(pendingPicture).toHaveBeenCalledOnce();
  const display = pendingPicture.mock.calls[0]![0];
  expect(display).toMatchObject({ file, maximumPixels: expect.any(Number), owner: { plugin: fixture.pluginId, app: "raster", instance: fixture.instanceId, window: fixture.windowId } });
  display.cancel();
  await result;
  expect(reading.aborted).toBe(true);
  expect(task.signal.aborted).toBe(false);
  expect(drop).toHaveBeenCalled();
  expect(finish).toHaveBeenCalledOnce();
  expect(release).not.toHaveBeenCalled();
  expect(notify.mock.calls).toEqual([["import-cancelled", fixture.fileName, "info"]]);
  expect(mocks.dispatch).not.toHaveBeenCalled();
});


test.each([
  { name: "picture.webp", type: "image/webp", webp: true, expected: true },
  { name: "picture.WEBP", type: "application/octet-stream", webp: true, expected: true },
  { name: "picture", type: "application/octet-stream", webp: true, expected: true },
  { name: "data", type: "application/octet-stream", webp: false, expected: false },
])("routes early pending preview by WebP type or header: $name", async ({name,type,webp,expected}) => {
 const head = webp ? Uint8Array.from([82,73,70,70,0,0,0,0,87,69,66,80]) : Uint8Array.from([1,2,3]);
 const file=new File([head],name,{type});file.slice=()=>({arrayBuffer:async()=>head.buffer}) as unknown as Blob;
 const read=Promise.withResolvers<unknown[]>(),started=Promise.withResolvers<void>(),drop=vi.fn(),task=new AbortController(),declaration=fixture.pendingRead;
 pendingPicture.mockClear();pendingPicture.mockReturnValueOnce({drop,sent:vi.fn(),ready:Promise.resolve(true)});mocks.selection.mockResolvedValueOnce([file]);mocks.read.mockImplementationOnce(()=>{started.resolve();return read.promise});
 const handle={pluginId:fixture.pluginId},app={id:"raster",controllerId:"raster",actions:[],windowKinds:[],commands:[{id:declaration.action,args:[{id:"pictureMaximumPixels",schema:{max:declaration.maximumPixels}}]}]},session={pluginId:fixture.pluginId,instanceId:fixture.instanceId,app,viewState:{windowId:fixture.windowId}};
 const core={mobile:false,scope:{rootRef:{}},documentTransferRef:{current:{trackDocumentTransfer:()=>({signal:task.signal,progress:vi.fn(),finish:vi.fn()}),notifyDocumentTransfer:vi.fn()}}};
 const work=applyRequestFileOpenEffect({originWindow:fixture.windowId,loadedPlugins:[{handle}],isCurrentEffectOwner:()=>true,resolvedTargetViewState:()=>session.viewState,effect:{requestFileOpen:{accept:"image/webp",readAs:"dataUrl",importAction:declaration.action,multiple:false,maxFileBytes:declaration.maximumBytes}},baseSession:session,core,applyDeferredResponse:vi.fn(),effectOwner:{inputSeq:3,source:null,plugin:handle,session}} as never);
 await started.promise;if(expected)await vi.waitFor(()=>expect(pendingPicture).toHaveBeenCalledOnce());else {await Promise.resolve();expect(pendingPicture).not.toHaveBeenCalled();}if(expected)expect(pendingPicture.mock.calls[0]![0].file).toBe(file);read.resolve([]);await work;
});


test.each(["completed", "owner retired", "cancelled"])("generic WebP sniff never delays reading or creates a thumbnail after %s",async(retirement)=>{
 const head=Uint8Array.from([82,73,70,70,0,0,0,0,87,69,66,80]),header=Promise.withResolvers<ArrayBuffer>(),file=new File([head],"picture",{type:"application/octet-stream"});let sniffs=0;file.slice=(_start,end)=>({arrayBuffer:()=>end===4096&&++sniffs>1?header.promise:Promise.resolve(head.buffer)}) as unknown as Blob;
 const read=Promise.withResolvers<unknown[]>(),started=Promise.withResolvers<void>(),task=new AbortController(),declaration=fixture.pendingRead;pendingPicture.mockClear();mocks.selection.mockResolvedValueOnce([file]);mocks.read.mockImplementationOnce(()=>{started.resolve();return read.promise});
 const handle={pluginId:fixture.pluginId},app={id:"raster",controllerId:"raster",actions:[],windowKinds:[],commands:[{id:declaration.action,args:[{id:"pictureMaximumPixels",schema:{max:declaration.maximumPixels}}]}]},session={pluginId:fixture.pluginId,instanceId:fixture.instanceId,app,viewState:{windowId:fixture.windowId}},core={mobile:false,scope:{rootRef:{}},documentTransferRef:{current:{trackDocumentTransfer:()=>({signal:task.signal,progress:vi.fn(),finish:vi.fn()}),notifyDocumentTransfer:vi.fn()}}};
 let current=true;
 const work=applyRequestFileOpenEffect({originWindow:fixture.windowId,loadedPlugins:[{handle}],isCurrentEffectOwner:()=>current,resolvedTargetViewState:()=>session.viewState,effect:{requestFileOpen:{accept:"image/webp",readAs:"dataUrl",importAction:declaration.action,multiple:false,maxFileBytes:declaration.maximumBytes}},baseSession:session,core,applyDeferredResponse:vi.fn(),effectOwner:{inputSeq:3,source:null,plugin:handle,session}} as never);
 await started.promise;expect(pendingPicture).not.toHaveBeenCalled();
 if(retirement==="completed"){read.resolve([]);await work;}else if(retirement==="owner retired")current=false;else task.abort();
 header.resolve(head.buffer);await Promise.resolve();await Promise.resolve();expect(pendingPicture).not.toHaveBeenCalled();
 if(retirement!=="completed"){read.resolve([]);await work;}
});

test("a signed Puzzle picker delivers the original manifest and held byte trees, then releases a rejected catalog", async () => {
  const factory = new IndexedDbDouble().factory;
  const store = browserBlobStore({ factory });
  vi.stubGlobal("indexedDB", factory);
  try {
    const manifest = '{"schema":"manifest","coordinate":-0.0,"description":"' + "ä".repeat(36_000) + '"}';
    const name = "test.puzzle-catalog.zip";
    const glb = Buffer.alloc(1_440_388, 0x74);
    glb.write("glTF");
    glb.writeUInt32LE(2, 4);
    glb.writeUInt32LE(glb.length, 8);
    glb.writeUInt32LE(4, 12);
    glb.write("JSON{}  ", 16);
    glb.writeUInt32LE(glb.length - 32, 24);
    glb.write("BIN\0", 28);
    const file = new NodeFile([writeZip([{ name: "catalog.json", bytes: new TextEncoder().encode(manifest) }, { name: "meshes/0.glb", bytes: glb }])], name);
    mocks.selection.mockResolvedValue([file]);
    const action = "importSnapshot";
    const app = {
      id: "puzzle3d", actions: [], windowKinds: [],
      commands: [{ id: action, args: [
        { id: "fileCatalog", schema: { kind: "string", options: [{ value: "manifest" }] } },
        { id: "fileCatalogAssets", schema: { kind: "string" } },
      ] }],
    };
    const session = { pluginId: "puzzle", instanceId: fixture.instanceId, app, viewState: { windowId: fixture.windowId } };
    const attachment = { session, documentId: "catalog-document", persistenceBindings: [{ kind: "browser", epoch: 1 }] };
    const commands: Record<string, string | number>[] = [];
    let observed: { refs: string[]; size: number | undefined; holders: number; exact: boolean } | undefined;
    let readError: unknown;
    const dispatchDirectBrowserActorCommand = vi.fn(async (_actor, invocation: { args: Record<string, string | number> }) => {
      const args = invocation.args;
      commands.push(args);
      if (Number(args.chunk) + 1 !== args.chunkCount) return { outcome: "applied" };
      try {
        const refs = JSON.parse(String(args.fileCatalogAssets));
        const reference = parseByteFileUrl(refs["0"]);
        observed = {
          refs: Object.keys(refs), size: reference?.byteSize, holders: (await store.holders()).length,
          exact: reference !== null && glb.equals(await readByteFile(reference, async hash => (await store.get(hash))?.bytes)),
        };
      } catch (error) { readError = error; }
      return { outcome: "rejected", reason: "catalog refused by the application" };
    });
    vi.mocked(ownedEffectInvocationV1).mockImplementation((_, command, args) => ({ command, args }) as never);
    const core = {
      openDocumentSessionsRef: { current: new Map([[attachment.documentId, attachment]]) },
      directBrowserActorForSession: () => ({}), dispatchDirectBrowserActorCommand,
      documentTransferRef: {
        current: {
          trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress: vi.fn(), finish: vi.fn() }),
          notifyDocumentTransfer: vi.fn(),
        },
      },
    };
    await applyRequestFileOpenEffect({
      loadedPlugins: [{ handle: { pluginId: session.pluginId } }], isCurrentEffectOwner: () => true,
      resolvedTargetViewState: () => session.viewState,
      effect: { requestFileOpen: { accept: ".zip", readAs: "dataUrl", importAction: action, multiple: false, maxFileBytes: 3 * 1024 * 1024 } },
      baseSession: session, core, applyDeferredResponse: vi.fn(), effectOwner: { browserActor: {}, inputSeq: 3 },
      uiTerminologyRef: { current: "native" }, showTransientNoticeRef: { current: vi.fn() },
    } as never);
    expect(mocks.read).not.toHaveBeenCalled();
    expect(commands).toHaveLength(3);
    expect(commands.map(({ payload }) => payload).join("")).toBe(manifest);
    for (const [chunk, args] of commands.entries()) {
      expect(args).toMatchObject({ name, fileCatalog: "manifest", fileCatalogAssets: commands[0]!.fileCatalogAssets, chunk, chunkCount: 3 });
    }
    expect(readError).toBeUndefined();
    expect(observed).toEqual({ refs: ["0"], size: glb.length, holders: 1, exact: true });
    expect(await store.holders()).toEqual([]);
  } finally {
    vi.mocked(ownedEffectInvocationV1).mockReset();
    vi.unstubAllGlobals();
  }
});
