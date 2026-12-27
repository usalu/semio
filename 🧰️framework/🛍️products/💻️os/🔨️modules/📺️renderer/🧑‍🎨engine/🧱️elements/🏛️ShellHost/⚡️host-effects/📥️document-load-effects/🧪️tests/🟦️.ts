import {afterEach,expect,test,vi} from "vitest";
import fixture from "./🔣️.json";
import {operationTasksV1} from "../../../../🧵️TaskManager/🟦️.tsx";
import {applyRequestFileOpenEffect} from "../🟦️.ts";
import {createSessionWorkLedgerV1} from "../../../🔀️surface-switch/🟦️.ts";
import {SemioFaultError} from "@semio-tech/framework";
import {syncShellLabelLocale} from "../../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import {droppedFileImportEffectV1} from "../../../../🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";
import {cancelOperationTaskV1,operationTasksSnapshotV1} from "../../../🏁️operation-settle/🧵️tasks/🟦️.ts";

const mocks=vi.hoisted(()=>({allowed:vi.fn(()=>true),response:{output:{operationId:"42",generation:"7"}},selection:vi.fn(),read:vi.fn(),dispatch:vi.fn(),gate:vi.fn(async()=>{})}));
vi.mock("../../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts",()=>({requestFileSelectionV1:mocks.selection,readSelectedFilesBoundedV1:mocks.read,requestFileOpen:vi.fn(),fileChooserAllowedV1:mocks.allowed,FileOpenSizeRefusalV1:class extends Error{}}));
vi.mock("../../../../🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts",()=>({makeEffectDispatchOne:(_plugin:unknown,session:unknown,sink:(response:unknown,session:unknown)=>Promise<void>)=>async(action:string,args:unknown)=>{mocks.dispatch(action,args);await mocks.gate();await sink(mocks.response,session);},ownedEffectInvocationV1:vi.fn()}));
vi.mock("../../../../🔌️PluginRuntime/🟦️.tsx",()=>({coerceWireBytes:vi.fn()}));

afterEach(()=>{vi.useRealTimers();vi.clearAllMocks();mocks.gate.mockReset();mocks.allowed.mockReturnValue(true);syncShellLabelLocale("en");mocks.gate.mockResolvedValue(undefined);});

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
