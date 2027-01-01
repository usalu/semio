import { blake3 } from "@noble/hashes/blake3.js";
import catalogRefusal from "../../../../../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/✍️artifact-editor/📥️catalog-file/🔣️refusal.json";
import { File as NodeFile } from "node:buffer";
import { writeZip } from "../../../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/🟦️.ts";
import { browserBlobStore } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { retireSavedByteFilesV1 } from "../../../../🛠️ShellHelpers/🗂️byte-file-import/🟦️.ts";
import { ownedEffectInvocationV1 } from "../../../../🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts";
import { parseByteFileUrl, readByteFile, visitByteFileBlobs } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import {afterEach,expect,test,vi} from "vitest";
import fixture from "./🔣️.json";
import {operationTasksV1} from "../../../../🧵️TaskManager/🟦️.tsx";
import {applyRequestFileOpenEffect} from "../🟦️.ts";
import { IMPORT_ANSWER_GRACE_MS, noteHostAnswerV1, noteImportEffectV1, watchHostAnswersV1 } from "../🛬️import-outcome/🟦️.ts";
import {createSessionWorkLedgerV1} from "../../../🔀️surface-switch/🟦️.ts";
import {IMPORT_CHUNK_BYTES,SemioFaultError} from "@semio-tech/framework";
import {syncShellLabelLocale} from "../../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import {droppedFileImportEffectV1} from "../../../../🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";
import {cancelOperationTaskV1,operationTasksSnapshotV1} from "../../../🏁️operation-settle/🧵️tasks/🟦️.ts";
import { cancelFileIntakeV1, fileIntakeSnapshotV1, subscribeFileIntakeV1, type FileIntakeRowV1 } from "../../../🏁️operation-settle/📥️handoff/intake.ts";
import intakeGlb from "./intake-glb.json";
import { writeGlbBlob } from "../../../../../../../../../../🔨️modules/🧊️3d/🗿️model/glb-blob.ts";
import { verifyModelGlbPreviewV1 } from "../../../../🛠️ShellHelpers/🧊️model-file/🟦️.ts";
import terminalFault from "./terminal-fault.json";
import { getEventListeners } from "node:events";

const acceptedCustody = async (_hashes: readonly string[], release: () => Promise<boolean>) => release();
const pendingPicture = vi.hoisted(() => vi.fn());
vi.mock("../../../../🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx", () => ({ showPendingImportV1: pendingPicture }));

const mocks=vi.hoisted(()=>({allowed:vi.fn(()=>true),response:{output:{operationId:"42",generation:"7"}},selection:vi.fn(),read:vi.fn(),dispatch:vi.fn(),gate:vi.fn(async()=>{})}));
vi.mock("../../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts", async importOriginal => ({
  ...await importOriginal<typeof import("../../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts")>(),
  requestFileSelectionV1: mocks.selection,
  readSelectedFilesBoundedV1: mocks.read,
  requestFileOpen: vi.fn(),
  fileChooserAllowedV1: mocks.allowed,
}));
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

for (const mode of ["typed", "typed-fault", "retired", "synchronous", "chunked", "cancel-queued", "cancel-admission", "superseded"] as const) test(`direct actor serializes non-pick imports (${mode})`, async () => {
  const { files, operations } = fixture.directImportFifo;
  const chunked = mode === "chunked";
  const firstChunk = Promise.withResolvers<void>();
  const firstAdmission = new AbortController();
  const cancelDuringAdmission = mode === "cancel-admission";
  mocks.read.mockImplementation(async (selected: { name: string }[]) => selected.map(file => ({
    name: file.name, contents: chunked && file.name === files[0] ? fixture.payload + "A".repeat(IMPORT_CHUNK_BYTES) : fixture.payload,
  })));
  vi.mocked(ownedEffectInvocationV1).mockImplementation((_, command, args) => ({ command, args }) as never);
  const completed = new Map<string, (value: { fault?: string }) => void>(), dispatched: string[] = [];
  let draining = false, firstCurrent = true;
  let queued = new AbortController();
  const actor = { retained: { actions: { watchOperationCompletion: (result: { started: { operationId: string } }, receive: (value: { fault?: string }) => void) => {
    if (draining) { queueMicrotask(() => receive({})); return () => {}; }
    completed.set(result.started.operationId, receive);
    return () => completed.delete(result.started.operationId);
  } } } };
  const dispatchDirectBrowserActorCommand = vi.fn(async (_actor, invocation: { args: { name: string; chunk: number; chunkCount: number } }) => {
    const { name, chunk, chunkCount } = invocation.args;
    dispatched.push(name);
    if (chunk + 1 < chunkCount) {
      await firstChunk.promise;
      return { outcome: "applied" };
    }
    const operationId = operations[files.indexOf(name)]!;
    if (cancelDuringAdmission && name === files[0]) await firstChunk.promise;
    return mode === "synchronous" ? { outcome: "applied" } : { outcome: "applied", started: { operationId, generation: fixture.generation } };
  });
  const handle = { pluginId: fixture.pluginId };
  const commands = mode === "superseded" ? [{ id: "importSnapshot", args: [
    { id: "fileDropSet", schema: { max: 1024 } },
    { id: "fileDropSetDocuments", schema: { options: [{ value: ".zip" }] } },
  ] }] : [];
  const session = { pluginId: fixture.pluginId, instanceId: fixture.instanceId, app: { id: "block3d", controllerId: "block3d", actions: [], commands, windowKinds: [], faultNotices: fixture.refusedImport.faultNotices }, viewState: { windowId: fixture.windowId } };
  const notify = vi.fn(), notice = vi.fn();
  let cancelObserved = false;
  const onAction = vi.fn(async () => {
    if (cancelDuringAdmission) {
      const receive = completed.get(operations[0]!);
      cancelObserved = receive !== undefined;
      receive?.({ fault: JSON.stringify({ code: "operation.cancelled", message: "Cancelled" }) });
    }
    return { kind: "applied" };
  });
  const core = { onActionRef: {current: onAction}, directBrowserActorForSession: () => actor, dispatchDirectBrowserActorCommand, openDocumentSessionsRef: { current: new Map() },
    documentTransferRef: { current: { trackDocumentTransfer: (name: string) => ({ signal: name === files[1] ? queued.signal : firstAdmission.signal, progress: vi.fn(), finish: vi.fn() }), notifyDocumentTransfer: notify } } };
  const open = (name: string) => {
    mocks.selection.mockResolvedValueOnce([{ name }]);
    return applyRequestFileOpenEffect({ loadedPlugins: [{ handle }], isCurrentEffectOwner: () => name !== files[0] || firstCurrent, resolvedTargetViewState: () => session.viewState,
      effect: { requestFileOpen: { accept: ".zip", readAs: "dataUrl", importAction: "importSnapshot", multiple: false, maxFileBytes: 1024 } },
      baseSession: session, core, applyDeferredResponse: vi.fn(), effectOwner: { browserActor: {}, inputSeq: 3 },
      uiTerminologyRef: { current: "native" }, showTransientNoticeRef: { current: notice } } as never);
  };
  const first = open(files[0]!);
  let second: Promise<void> | undefined;
  try {
    if (chunked || cancelDuringAdmission) await vi.waitFor(() => expect(dispatched).toEqual([files[0]]));
    else if (mode !== "synchronous") await vi.waitFor(() => expect(completed.has(operations[0]!)).toBe(true));
    else await first;
    second = open(files[1]!);
    await vi.waitFor(() => expect(mocks.selection).toHaveBeenCalledTimes(2));
    if (mode !== "synchronous") {
      await vi.waitFor(() => expect(mocks.read).toHaveBeenCalledTimes(2));
      await Promise.resolve();
      expect(dispatched).toEqual([files[0]]);
      if (mode === "cancel-queued") {
        let cancelled = false;
        void second.then(() => { cancelled = true; });
        queued.abort();
        await vi.waitFor(() => expect(cancelled).toBe(true));
        queued = new AbortController();
        second = open(files[1]!);
        await vi.waitFor(() => expect(mocks.read).toHaveBeenCalledTimes(3));
        expect(dispatched).toEqual([files[0]]);
      }
      if (chunked) {
        firstChunk.resolve();
        await vi.waitFor(() => expect(completed.has(operations[0]!)).toBe(true));
        expect(dispatched).toEqual([files[0], files[0]]);
      }
      if (mode === "superseded") {
        expect(onAction).toHaveBeenCalledOnce();
        expect(onAction).toHaveBeenCalledWith(
          expect.objectContaining({ action: "cancelTypedOperation", args: { operationId: BigInt(operations[0]!).toString(16).padStart(16, "0"), generation: fixture.generationHex } }),
          undefined, false, undefined, expect.objectContaining({ inputSeq: 3 }),
        );
      }
      if (cancelDuringAdmission) {
        firstAdmission.abort();
        firstChunk.resolve();
        await vi.waitFor(() => expect(onAction).toHaveBeenCalledOnce());
        expect(cancelObserved).toBe(true);
        expect(onAction).toHaveBeenCalledWith(
          expect.objectContaining({ action: "cancelTypedOperation", args: { operationId: BigInt(operations[0]!).toString(16).padStart(16, "0"), generation: fixture.generationHex } }),
          undefined, false, undefined, expect.objectContaining({ inputSeq: 3 }),
        );
      } else {
        if (mode === "retired") firstCurrent = false;
        const failure = mode === "typed-fault" || mode === "retired" || mode === "superseded";
        completed.get(operations[0]!)!(failure ? { fault: JSON.stringify(fixture.refusedImport.refusal) } : {});
      }
      await vi.waitFor(() => expect(completed.has(operations[1]!)).toBe(true));
      completed.get(operations[1]!)!({});
    }
    await Promise.all([first, second]);
    expect(dispatched).toEqual(chunked ? [files[0], ...files] : files);
    expect(dispatchDirectBrowserActorCommand).toHaveBeenCalledWith(actor, expect.anything(), session.viewState, 3, true);
    if (mode === "cancel-queued") expect(notify.mock.calls).toEqual([["import-cancelled", files[1], "info"]]);
    else if (cancelDuringAdmission) expect(notify.mock.calls).toEqual([["import-cancelled", files[0], "info"]]);
    else expect(notify).not.toHaveBeenCalled();
    if (mode === "typed-fault") expect(notice.mock.calls).toEqual([[fixture.refusedImport.expected.en.text, fixture.refusedImport.expected.en.kind, fixture.refusedImport.expected.en.code]]);
    else expect(notice).not.toHaveBeenCalled();
  } finally {
    draining = true;
    firstChunk.resolve();
    for (const receive of [...completed.values()]) receive({});
    await Promise.allSettled([first, ...(second ? [second] : [])]);
  }
});

test("a dropped file is read under the port's limit and imported without opening a picker", async () => {
  let finishRead!: () => void;
  const pendingRead = new Promise<void>(resolve => { finishRead = resolve; });
  mocks.read.mockImplementation(async (_files, _encoding, _maximum, control) => { control.progress(1, 2); await pendingRead; return [{ name: "chair.glb", contents: "data:model" }]; });
  const file = new File(["x"], "chair.glb"), finish = vi.fn(), effectOwner = { inputSeq: 3 };
  const handle = { pluginId: "studio", subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {} };
  const session = { pluginId: "studio", instanceId: 1, app: { id: "studio", actions: [], windowKinds: [] }, viewState: { windowId: "scene" } };
  Object.assign(effectOwner, { plugin: handle, session });
  mocks.response = {} as never;
  const core = { sessionWorkRef: { current: createSessionWorkLedgerV1() }, openDocumentSessionsRef: { current: new Map() }, documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress: vi.fn(), finish }), notifyDocumentTransfer: vi.fn() } } };
  const effect = droppedFileImportEffectV1({ action: "importModel", accept: [".glb"], maximumBytes: 1024 }, [file]);
  const operation = applyRequestFileOpenEffect({ loadedPlugins: [{ handle }], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState, effect, baseSession: session, core, applyDeferredResponse: vi.fn(async () => {}), effectOwner } as never);
  await vi.waitFor(() => expect(fileIntakeSnapshotV1(core.documentTransferRef)).toMatchObject([{ title: "chair.glb", completed: 1, total: 2 }]));
  expect(mocks.dispatch).not.toHaveBeenCalled();
  finishRead(); await operation;
  expect(fileIntakeSnapshotV1(core.documentTransferRef)).toEqual([]);
  expect(mocks.selection).not.toHaveBeenCalled();
  expect(mocks.read).toHaveBeenCalledWith([file], "dataUrl", 1024, expect.anything());
  expect(mocks.dispatch).toHaveBeenCalledWith("importModel", expect.objectContaining({ name: "chair.glb", payload: "data:model" }));
  expect(finish).toHaveBeenCalledOnce();
});


for (const [stage, superseded] of [["reading", false], ["encoding", false], ["encoding", true]] as const) test(`${superseded ? "superseded" : "cancelled"} GLB drop during ${stage} retires its intake and the next drop is delivered`, async () => {
  const actual = await vi.importActual<typeof import("../../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts")>("../../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts");
  mocks.read.mockImplementation(actual.readSelectedFilesBoundedV1);
  vi.stubGlobal("FileReader", undefined);
  const makeGlb = (padding: number): Uint8Array => {
    const json = Buffer.from(JSON.stringify({ asset: { version: intakeGlb.assetVersion }, extras: { padding: "x".repeat(padding) } }), "utf8");
    const chunkLength = (json.length + 3) & ~3;
    const bytes = Buffer.alloc(20 + chunkLength, 0x20);
    bytes.write("glTF", 0, "ascii"); bytes.writeUInt32LE(2, 4); bytes.writeUInt32LE(bytes.length, 8);
    bytes.writeUInt32LE(chunkLength, 12); bytes.writeUInt32LE(0x4e4f534a, 16); json.copy(bytes, 20);
    expect(bytes.toString("ascii", 0, 4)).toBe("glTF");
    expect(bytes.readUInt32LE(8)).toBe(bytes.length);
    expect(JSON.parse(bytes.subarray(20).toString("utf8")).asset.version).toBe(intakeGlb.assetVersion);
    return bytes;
  };
  const file = new NodeFile([makeGlb(stage === "reading" ? intakeGlb.paddingCharacters : intakeGlb.encodingPaddingCharacters)], intakeGlb.name, { type: "model/gltf-binary" });
  const slice = file.slice.bind(file); let calls = 0, release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  vi.spyOn(file, "slice").mockImplementation((start, end, type) => {
    const part = slice(start, end, type);
    if (++calls === 2 && stage === "reading") { const read = part.arrayBuffer.bind(part); Object.defineProperty(part, "arrayBuffer", { value: async () => { await held; return read(); } }); }
    return part;
  });
  const handle = { pluginId: "studio", subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {} };
  const session = { pluginId: "studio", instanceId: 1, app: { id: "studio", actions: [], windowKinds: [] }, viewState: { windowId: "scene" } };
  const effectOwner = { inputSeq: 3, plugin: handle, session }, sink = vi.fn(async () => {}), finish = vi.fn(), notify = vi.fn();
  let controller = new AbortController();
  let current = true;
  const core = { sessionWorkRef: { current: createSessionWorkLedgerV1() }, openDocumentSessionsRef: { current: new Map() }, documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: controller.signal, cancel: () => controller.abort(), progress: vi.fn(), finish }), notifyDocumentTransfer: notify } } };
  const open = (selected: NodeFile) => applyRequestFileOpenEffect({ loadedPlugins: [{ handle }], isCurrentEffectOwner: () => current, resolvedTargetViewState: () => session.viewState, effect: droppedFileImportEffectV1({ action: "importModel", accept: [".glb"], maximumBytes: intakeGlb.maximumBytes }, [selected as unknown as File]), baseSession: session, core, applyDeferredResponse: sink, effectOwner } as never);
  let boundary!: (row: FileIntakeRowV1) => void;
  const reached = new Promise<FileIntakeRowV1>(resolve => { boundary = resolve; });
  const seen: FileIntakeRowV1[] = [];
  const unsubscribe = subscribeFileIntakeV1(core.documentTransferRef, () => {
    const row = fileIntakeSnapshotV1(core.documentTransferRef)[0];
    if (row) seen.push(row);
    const expected = stage === "reading" ? intakeGlb.readChunkBytes : intakeGlb.encodingYieldBytes;
    if (row?.phase === stage && row.completed === expected) boundary(row);
  });
  try {
    mocks.response = {} as never;
    const first = open(file);
    const row = await Promise.race([reached, first.then(() => null)]);
    expect(row).toMatchObject({ title: intakeGlb.name, phase: stage, total: file.size });
    if (stage === "reading") await vi.waitFor(() => expect(calls).toBe(2));
    if (superseded) current = false;
    else {
      expect(cancelFileIntakeV1(core.documentTransferRef, row!.id)).toBe(true);
      expect(controller.signal.aborted).toBe(true);
      expect(fileIntakeSnapshotV1(core.documentTransferRef)[0]!.cancelling).toBe(true);
    }
    release(); await first;
    expect(fileIntakeSnapshotV1(core.documentTransferRef)).toEqual([]);
    expect(seen.some((entry) => entry.cancelling)).toBe(true);
    expect(seen).not.toContainEqual(expect.objectContaining({ phase: "encoding", completed: file.size }));
    expect(mocks.dispatch).not.toHaveBeenCalled(); expect(sink).not.toHaveBeenCalled();
    expect(finish).toHaveBeenCalledTimes(1);
    controller = new AbortController();
    current = true;
    await open(new NodeFile([makeGlb(0)], "next.glb", { type: "model/gltf-binary" }));
    expect(mocks.dispatch).toHaveBeenCalledOnce();
    expect(mocks.dispatch).toHaveBeenCalledWith("importModel", expect.objectContaining({ name: "next.glb", payload: expect.stringMatching(/^data:model\/gltf-binary;base64,/) }));
    expect(sink).toHaveBeenCalledOnce(); expect(finish).toHaveBeenCalledTimes(2);
    expect(fileIntakeSnapshotV1(core.documentTransferRef)).toEqual([]);
  } finally { unsubscribe(); release(); vi.unstubAllGlobals(); mocks.read.mockReset(); }
});


test("superseded drop stops its bounded read before the next chunk", async () => {
  const actual = await vi.importActual<typeof import("../../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts")>("../../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts");
  mocks.read.mockImplementation(actual.readSelectedFilesBoundedV1); vi.stubGlobal("FileReader", undefined);
  const json = Buffer.from(JSON.stringify({ asset: { version: intakeGlb.assetVersion }, extras: { padding: "x".repeat(2 * intakeGlb.readChunkBytes + 128) } }), "utf8");
  const bytes = Buffer.alloc(20 + ((json.length + 3) & ~3), 0x20);
  bytes.write("glTF", 0, "ascii"); bytes.writeUInt32LE(2, 4); bytes.writeUInt32LE(bytes.length, 8); bytes.writeUInt32LE(bytes.length - 20, 12); bytes.writeUInt32LE(0x4e4f534a, 16); json.copy(bytes, 20);
  expect(JSON.parse(bytes.subarray(20).toString("utf8")).asset.version).toBe(intakeGlb.assetVersion);
  const file = new NodeFile([bytes], intakeGlb.name, { type: "model/gltf-binary" });
  const slice = file.slice.bind(file); let calls = 0, release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  vi.spyOn(file, "slice").mockImplementation((start, end, type) => { const part = slice(start, end, type); if (++calls === 2) { const read = part.arrayBuffer.bind(part); Object.defineProperty(part, "arrayBuffer", { value: async () => { await held; return read(); } }); } return part; });
  const handle = { pluginId: "studio", subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {} };
  const session = { pluginId: "studio", instanceId: 1, app: { id: "studio", actions: [], windowKinds: [] }, viewState: { windowId: "scene" } };
  const effectOwner = { inputSeq: 3, plugin: handle, session }, sink = vi.fn(async () => {}), finish = vi.fn(), notify = vi.fn(), controller = new AbortController();
  const core = { sessionWorkRef: { current: createSessionWorkLedgerV1() }, openDocumentSessionsRef: { current: new Map() }, documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: controller.signal, cancel: () => controller.abort(), progress: vi.fn(), finish }), notifyDocumentTransfer: notify } } };
  let current = true;
  try {
    const operation = applyRequestFileOpenEffect({ loadedPlugins: [{ handle }], isCurrentEffectOwner: () => current, resolvedTargetViewState: () => session.viewState, effect: droppedFileImportEffectV1({ action: "importModel", accept: [".glb"], maximumBytes: 900_000 }, [file as unknown as File]), baseSession: session, core, applyDeferredResponse: sink, effectOwner } as never);
    await vi.waitFor(() => expect(fileIntakeSnapshotV1(core.documentTransferRef)).toMatchObject([{ completed: intakeGlb.readChunkBytes, total: file.size }]));
    expect(calls).toBe(2); current = false; release(); await operation;
    expect(calls).toBe(2); expect(mocks.dispatch).not.toHaveBeenCalled(); expect(sink).not.toHaveBeenCalled();
    expect(fileIntakeSnapshotV1(core.documentTransferRef)).toEqual([]); expect(finish).toHaveBeenCalledOnce(); expect(notify).not.toHaveBeenCalled();
  } finally { release(); vi.unstubAllGlobals(); mocks.read.mockReset(); }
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

test("a cancelled queued mesh import finishes before its predecessor and keeps the successor ordered", async () => {
  const { names, operations, dispatchOrder, notice } = fixture.queuedMeshImport;
  const settles = new Map<bigint, (value: unknown) => void>();
  const order: string[] = [];
  const selected = new Map<string, { signal: AbortController; finish: ReturnType<typeof vi.fn> }>();
  const notify = vi.fn(), onAction = vi.fn();
  const ledger = createSessionWorkLedgerV1();
  mocks.read.mockImplementation(async (files: { name: string }[]) => files.map(file => ({ name: file.name, contents: fixture.payload })));
  mocks.dispatch.mockImplementation((_action: string, args: { name: string }) => {
    mocks.response = { output: { operationId: operations[order.length]!, generation: fixture.generation } };
    order.push(args.name);
  });
  const session = { pluginId: fixture.pluginId, instanceId: fixture.instanceId, app: { id: "block3d", controllerId: "block3d", actions: [], windowKinds: [] }, viewState: { windowId: fixture.windowId } };
  const handle = { pluginId: fixture.pluginId, subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {} };
  const effectOwner = { inputSeq: 3, source: null, plugin: handle, session };
  const core = {
    sessionWorkRef: { current: ledger }, openDocumentSessionsRef: { current: new Map() }, operationRevealDelay: 1,
    onActionRef: { current: onAction },
    awaitOperationSettle: (_handle: unknown, _instance: number, operation: bigint) => new Promise(resolve => settles.set(operation, resolve)),
    documentTransferRef: { current: {
      trackDocumentTransfer(name: string) {
        const signal = new AbortController();
        const finish = vi.fn();
        selected.set(name, { signal, finish });
        return { signal: signal.signal, progress() {}, finish };
      },
      notifyDocumentTransfer: notify,
    } },
  };
  const open = (name: string) => {
    mocks.selection.mockResolvedValueOnce([new File([], name, { type: "model/gltf-binary" })]);
    return applyRequestFileOpenEffect({ loadedPlugins: [{ handle }], isCurrentEffectOwner: () => true,
      resolvedTargetViewState: () => session.viewState, effect: { requestFileOpen: { accept: ".glb", readAs: "dataUrl", importAction: "importMesh", multiple: false, maxFileBytes: 1024 } },
      baseSession: session, core, applyDeferredResponse: async () => {}, effectOwner, uiTerminologyRef: { current: "native" }, showTransientNoticeRef: { current: vi.fn() } } as never);
  };
  const active = BigInt(operations[0]!), following = BigInt(operations[1]!);
  const settle = (operation: bigint) => settles.get(operation)?.({ instanceId: session.instanceId, operation });
  await open(names[0]!);
  await vi.waitFor(() => expect(settles.has(active)).toBe(true));
  const cancelled = open(names[1]!);
  await vi.waitFor(() => expect(mocks.read).toHaveBeenCalledTimes(2));
  await new Promise(resolve => setTimeout(resolve, 0));
  const next = open(names[2]!);
  try {
    await vi.waitFor(() => expect(mocks.read).toHaveBeenCalledTimes(3));
    selected.get(names[1]!)!.signal.abort();
    await vi.waitFor(() => expect(selected.get(names[1]!)!.finish).toHaveBeenCalledOnce(), { timeout: 350 });
    expect(order).toEqual(dispatchOrder.slice(0, 1));
    expect(notify.mock.calls).toEqual([notice]);
    expect(onAction).not.toHaveBeenCalled();
  } finally {
    settle(active);
    await cancelled;
    await next;
    await vi.waitFor(() => expect(settles.has(following)).toBe(true));
    settle(following);
  }
  expect(order).toEqual(dispatchOrder);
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

for (const row of fixture.importDelayedAnswers) test(`a settled import waits for its delayed ${row.answer}`, async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  mocks.selection.mockResolvedValue([{ name: row.file }]);
  mocks.read.mockResolvedValue([{ name: row.file, contents: fixture.payload }]);
  mocks.response = { output: { operationId: fixture.operationId, generation: fixture.generation } };
  let settle!: (value: unknown) => void, byte = 1;
  const notify = vi.fn(), visible: string[] = [];
  const reads = vi.fn(async (id: number) => ({ parent_pack: Uint8Array.of(id === 999 ? 1 : byte), parent_spr: Uint8Array.of(0), members: [] }));
  const session = { pluginId: fixture.pluginId, instanceId: fixture.instanceId, app: { id: "block3d", controllerId: "block3d", actions: [], windowKinds: [] }, viewState: { windowId: fixture.windowId } };
  const handle = { pluginId: fixture.pluginId, readAppDocumentArchive: reads, loadAppDocumentArchive: vi.fn(), createApp: vi.fn(async () => 999), destroyApp: vi.fn(async () => {}), subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {} };
  const effectOwner = { inputSeq: 3, source: null, plugin: handle, session };
  const core = { sessionWorkRef: { current: createSessionWorkLedgerV1() }, openDocumentSessionsRef: { current: new Map() }, operationRevealDelay: 1, onActionRef: { current: vi.fn() },
    awaitOperationSettle: () => new Promise(resolve => { settle = resolve; }),
    documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress: () => {}, finish: () => {} }), notifyDocumentTransfer: notify } } };
  await applyRequestFileOpenEffect({ loadedPlugins: [{ handle }], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState,
    effect: { requestFileOpen: { accept: ".zip", readAs: "dataUrl", importAction: "importSnapshot", multiple: false, maxFileBytes: 1024 } },
    baseSession: session, core, applyDeferredResponse: async () => {}, effectOwner, selectedFileOperations: {}, uiTerminologyRef: { current: "native" }, showTransientNoticeRef: { current: vi.fn() } } as never);
  await vi.waitFor(() => expect(settle).toBeDefined());
  settle({ instanceId: fixture.instanceId, operation: BigInt(fixture.operationId), requestedEffects: [] });
  await vi.waitFor(() => expect(reads).toHaveBeenCalledTimes(2));
  expect(notify).not.toHaveBeenCalled();
  await vi.advanceTimersByTimeAsync(row.delayMs);
  if (row.answer === "refusal") {
    visible.push(row.message);
    noteImportEffectV1(handle, fixture.instanceId, { notify: { message: row.message } });
    await vi.advanceTimersByTimeAsync(IMPORT_ANSWER_GRACE_MS + 1);
    expect(visible).toEqual([row.message]);
  } else {
    noteHostAnswerV1(handle, fixture.instanceId, "loading");
    await vi.advanceTimersByTimeAsync(IMPORT_ANSWER_GRACE_MS + 1);
    expect(notify).not.toHaveBeenCalled();
    byte = 2;
    noteHostAnswerV1(handle, fixture.instanceId, "loaded");
    await vi.advanceTimersByTimeAsync(0);
    expect(byte).toBe(2);
  }
  expect(notify).not.toHaveBeenCalled();
});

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

const streamedCatalogFactory = new IndexedDbDouble().factory;

const streamedCatalogInputs = fixture.streamedCatalogs.flatMap(law => (["picker", "drop"] as const).map(input => ({ ...law, input })));
test.each(streamedCatalogInputs)("the $app $input stages a stored catalog beyond its document payload allowance", async law => {
  const factory = streamedCatalogFactory;
  const store = browserBlobStore({ factory });
  vi.stubGlobal("indexedDB", factory);
  vi.stubGlobal("FileReader", undefined);
  try {
    const rows = '[{"url":"semio-catalog:meshes/0.glb"}]';
    const projection = law.schema === "manifest"
      ? ',"objectKinds":[{"representations":' + rows + '}]'
      : ',"representations":' + rows;
    const manifest = '{"schema":"' + law.schema + '"' + projection + ',"coordinate":-0.0,"description":"' + "ä".repeat(law.descriptionChars) + '"}';
    const name = "test.puzzle-catalog.zip";
    const glb = Buffer.alloc(law.meshBytes, 0x74);
    glb.write("glTF");
    glb.writeUInt32LE(2, 4);
    glb.writeUInt32LE(glb.length, 8);
    glb.writeUInt32LE(4, 12);
    glb.write("JSON{}  ", 16);
    glb.writeUInt32LE(glb.length - 32, 24);
    glb.write("BIN\0", 28);
    const file = new NodeFile([writeZip([{ name: "catalog.json", bytes: new TextEncoder().encode(manifest) }, { name: "meshes/0.glb", bytes: glb }])], name);
    expect(file.size).toBeGreaterThan(law.requestBytes);
    if (law.input === "picker") mocks.selection.mockResolvedValue([file]);
    const action = "importSnapshot";
    const app = {
      id: law.app, actions: [], windowKinds: [],
      commands: [{ id: action, args: [
        { id: "fileCatalog", schema: { kind: "string", options: [{ value: law.schema }] } },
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
      effect: law.input === "drop"
        ? droppedFileImportEffectV1({ action, accept: [".zip"], maximumBytes: law.requestBytes }, [file])
        : { requestFileOpen: { accept: ".zip", readAs: "dataUrl", importAction: action, multiple: false, maxFileBytes: law.requestBytes } },
      baseSession: session, core, applyDeferredResponse: vi.fn(), effectOwner: { browserActor: {}, inputSeq: 3 },
      uiTerminologyRef: { current: "native" }, showTransientNoticeRef: { current: vi.fn() },
    } as never);
    expect(mocks.selection).toHaveBeenCalledTimes(law.input === "picker" ? 1 : 0);
    expect(mocks.read).not.toHaveBeenCalled();
    const chunkCount = Math.ceil(Buffer.byteLength(manifest, "utf8") / IMPORT_CHUNK_BYTES);
    expect(commands).toHaveLength(chunkCount);
    expect(commands.map(({ payload }) => payload).join("")).toBe(manifest);
    for (const [chunk, args] of commands.entries()) {
      expect(args).toMatchObject({ name, fileCatalog: law.schema, fileCatalogAssets: commands[0]!.fileCatalogAssets, chunk, chunkCount });
    }
    expect(readError).toBeUndefined();
    expect(observed).toEqual({ refs: ["0"], size: glb.length, holders: 1, exact: true });
    expect(await store.holders()).toEqual([]);
  } finally {
    vi.mocked(ownedEffectInvocationV1).mockReset();
    vi.unstubAllGlobals();
  }
});

test.each(streamedCatalogInputs)("the $app $input keeps catalog roots after actor completion until durable coverage", async law => {
  const factory = streamedCatalogFactory;
  const store = browserBlobStore({ factory });
  vi.stubGlobal("indexedDB", factory);
  vi.stubGlobal("FileReader", undefined);
  try {
    const rows = '[{"url":"semio-catalog:meshes/0.glb"}]';
    const projection = law.schema === "manifest"
      ? ',"objectKinds":[{"representations":' + rows + '}]'
      : ',"representations":' + rows;
    const manifest = '{"schema":"' + law.schema + '"' + projection + ',"coordinate":-0.0,"description":"' + "ä".repeat(law.descriptionChars) + '"}';
    const name = "test.puzzle-catalog.zip";
    const glb = Buffer.alloc(law.meshBytes, 0x74);
    glb.write("glTF");
    glb.writeUInt32LE(2, 4);
    glb.writeUInt32LE(glb.length, 8);
    glb.writeUInt32LE(4, 12);
    glb.write("JSON{}  ", 16);
    glb.writeUInt32LE(glb.length - 32, 24);
    glb.write("BIN\0", 28);
    const file = new NodeFile([writeZip([{ name: "catalog.json", bytes: new TextEncoder().encode(manifest) }, { name: "meshes/0.glb", bytes: glb }])], name);
    expect(file.size).toBeGreaterThan(law.requestBytes);
    if (law.input === "picker") mocks.selection.mockResolvedValue([file]);
    const action = "importSnapshot";
    const app = {
      id: law.app, actions: [], windowKinds: [],
      commands: [{ id: action, args: [
        { id: "fileCatalog", schema: { kind: "string", options: [{ value: law.schema }] } },
        { id: "fileCatalogAssets", schema: { kind: "string" } },
      ] }],
    };
    const session = { pluginId: "puzzle", instanceId: fixture.instanceId, app, viewState: { windowId: fixture.windowId } };
    const attachment = { session, documentId: "catalog-document", persistenceBindings: [{ kind: "browser", epoch: 1 }] };
    const commands: Record<string, string | number>[] = [];
    let observed: { refs: string[]; size: number | undefined; holders: number; exact: boolean } | undefined;
    let readError: unknown;
    let selectedReference: string | undefined;
    let terminalCount = 0;
    const actor = { retained: { actions: { watchOperationCompletion: (_result: unknown, receive: (result: object) => void) => { queueMicrotask(() => { terminalCount++; receive({}); }); return () => {}; } } } };
    const dispatchDirectBrowserActorCommand = vi.fn(async (_actor, invocation: { args: Record<string, string | number> }) => {
      const args = invocation.args;
      commands.push(args);
      if (Number(args.chunk) + 1 !== args.chunkCount) return { outcome: "applied" };
      try {
        const refs = JSON.parse(String(args.fileCatalogAssets));
        selectedReference = refs["0"];
        const reference = parseByteFileUrl(refs["0"]);
        observed = {
          refs: Object.keys(refs), size: reference?.byteSize, holders: (await store.holders()).length,
          exact: reference !== null && glb.equals(await readByteFile(reference, async hash => (await store.get(hash))?.bytes)),
        };
      } catch (error) { readError = error; }
      return { outcome: "applied", started: { operationId: "42", generation: "1" } };
    });
    vi.mocked(ownedEffectInvocationV1).mockImplementation((_, command, args) => ({ command, args }) as never);
    const core = {
      openDocumentSessionsRef: { current: new Map([[attachment.documentId, attachment]]) },
      directBrowserActorForSession: () => actor, dispatchDirectBrowserActorCommand,
      documents: { browserWriteGoneV1: () => false, withSavedBrowserBlobCustodyV1: async (_key: string, _hashes: readonly string[], current: () => boolean, release: () => Promise<boolean>) => current() && release(), savedBrowserBlobHashesV1: async () => [] },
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
      effect: law.input === "drop"
        ? droppedFileImportEffectV1({ action, accept: [".zip"], maximumBytes: law.requestBytes }, [file])
        : { requestFileOpen: { accept: ".zip", readAs: "dataUrl", importAction: action, multiple: false, maxFileBytes: law.requestBytes } },
      baseSession: session, core, applyDeferredResponse: vi.fn(), effectOwner: { browserActor: {}, inputSeq: 3 },
      uiTerminologyRef: { current: "native" }, showTransientNoticeRef: { current: vi.fn() },
    } as never);
    expect(mocks.selection).toHaveBeenCalledTimes(law.input === "picker" ? 1 : 0);
    expect(mocks.read).not.toHaveBeenCalled();
    const chunkCount = Math.ceil(Buffer.byteLength(manifest, "utf8") / IMPORT_CHUNK_BYTES);
    expect(commands).toHaveLength(chunkCount);
    expect(commands.map(({ payload }) => payload).join("")).toBe(manifest);
    for (const [chunk, args] of commands.entries()) {
      expect(args).toMatchObject({ name, fileCatalog: law.schema, fileCatalogAssets: commands[0]!.fileCatalogAssets, chunk, chunkCount });
    }
    expect(readError).toBeUndefined();
    expect(observed).toEqual({ refs: ["0"], size: glb.length, holders: 1, exact: true });
    expect(terminalCount).toBe(1);
    expect((await store.holders()).length).toBe(1);
    const reference = parseByteFileUrl(selectedReference!)!;
    const hashes = new Set<string>();
    await visitByteFileBlobs(reference, async hash => (await store.get(hash))?.bytes, link => { hashes.add(link.hash); });
    const saved = [...hashes];
    expect(saved.length).toBeGreaterThan(1);
    await retireSavedByteFilesV1(attachment, async () => saved.slice(1), () => true, acceptedCustody);
    expect((await store.holders()).length).toBe(1);
    expect(await store.hold("browser:catalog-document", saved)).toEqual([]);
    await retireSavedByteFilesV1(attachment, async () => saved, () => true, acceptedCustody);
    expect(await store.holders()).toEqual(["browser:catalog-document"]);
    expect(glb.equals(await readByteFile(reference, async hash => (await store.get(hash))?.bytes))).toBe(true);
    await store.acknowledge("browser:catalog-document");
    expect(await store.holders()).toEqual([]);
  } finally {
    vi.mocked(ownedEffectInvocationV1).mockReset();
    vi.unstubAllGlobals();
  }
});


test.each(streamedCatalogInputs)("the $app $input retires already durable catalog roots after confirmed actor completion", async law => {
  const factory = streamedCatalogFactory;
  const store = browserBlobStore({ factory });
  vi.stubGlobal("indexedDB", factory);
  vi.stubGlobal("FileReader", undefined);
  try {
    const rows = '[{"url":"semio-catalog:meshes/0.glb"}]';
    const projection = law.schema === "manifest"
      ? ',"objectKinds":[{"representations":' + rows + '}]'
      : ',"representations":' + rows;
    const manifest = '{"schema":"' + law.schema + '"' + projection + ',"coordinate":-0.0,"description":"' + "ä".repeat(law.descriptionChars) + '"}';
    const name = "test.puzzle-catalog.zip";
    const glb = Buffer.alloc(law.meshBytes, 0x74);
    glb.write("glTF");
    glb.writeUInt32LE(2, 4);
    glb.writeUInt32LE(glb.length, 8);
    glb.writeUInt32LE(4, 12);
    glb.write("JSON{}  ", 16);
    glb.writeUInt32LE(glb.length - 32, 24);
    glb.write("BIN\0", 28);
    const file = new NodeFile([writeZip([{ name: "catalog.json", bytes: new TextEncoder().encode(manifest) }, { name: "meshes/0.glb", bytes: glb }])], name);
    expect(file.size).toBeGreaterThan(law.requestBytes);
    if (law.input === "picker") mocks.selection.mockResolvedValue([file]);
    const action = "importSnapshot";
    const app = {
      id: law.app, actions: [], windowKinds: [],
      commands: [{ id: action, args: [
        { id: "fileCatalog", schema: { kind: "string", options: [{ value: law.schema }] } },
        { id: "fileCatalogAssets", schema: { kind: "string" } },
      ] }],
    };
    const session = { pluginId: "puzzle", instanceId: fixture.instanceId, app, viewState: { windowId: fixture.windowId } };
    const attachment = { session, documentId: "catalog-document", persistenceBindings: [{ kind: "browser", epoch: 1 }] };
    const commands: Record<string, string | number>[] = [];
    let observed: { refs: string[]; size: number | undefined; holders: number; exact: boolean } | undefined;
    let readError: unknown;
    const saved: string[] = [];
    let selectedReference: string | undefined;
    let terminalCount = 0;
    const actor = { retained: { actions: { watchOperationCompletion: (_result: unknown, receive: (result: object) => void) => { queueMicrotask(() => { terminalCount++; receive({}); }); return () => {}; } } } };
    const dispatchDirectBrowserActorCommand = vi.fn(async (_actor, invocation: { args: Record<string, string | number> }) => {
      const args = invocation.args;
      commands.push(args);
      if (Number(args.chunk) + 1 !== args.chunkCount) return { outcome: "applied" };
      try {
        const refs = JSON.parse(String(args.fileCatalogAssets));
        selectedReference = refs["0"];
        const reference = parseByteFileUrl(refs["0"]);
        if (reference !== null) {
          await visitByteFileBlobs(reference, async hash => (await store.get(hash))?.bytes, (link, bytes) => { expect(Buffer.from(blake3(bytes)).toString("hex")).toBe(link.hash); saved.push(link.hash); });
          expect(await store.hold("browser:catalog-document", saved)).toEqual([]);
        }
        observed = {
          refs: Object.keys(refs), size: reference?.byteSize, holders: (await store.holders()).length,
          exact: reference !== null && glb.equals(await readByteFile(reference, async hash => (await store.get(hash))?.bytes)),
        };
      } catch (error) { readError = error; }
      return { outcome: "applied", started: { operationId: "42", generation: "1" } };
    });
    vi.mocked(ownedEffectInvocationV1).mockImplementation((_, command, args) => ({ command, args }) as never);
    const core = {
      openDocumentSessionsRef: { current: new Map([[attachment.documentId, attachment]]) },
      directBrowserActorForSession: () => actor, dispatchDirectBrowserActorCommand,
      documents: { browserWriteGoneV1: () => false, withSavedBrowserBlobCustodyV1: async (_key: string, _hashes: readonly string[], current: () => boolean, release: () => Promise<boolean>) => current() && release(), savedBrowserBlobHashesV1: async () => saved },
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
      effect: law.input === "drop"
        ? droppedFileImportEffectV1({ action, accept: [".zip"], maximumBytes: law.requestBytes }, [file])
        : { requestFileOpen: { accept: ".zip", readAs: "dataUrl", importAction: action, multiple: false, maxFileBytes: law.requestBytes } },
      baseSession: session, core, applyDeferredResponse: vi.fn(), effectOwner: { browserActor: {}, inputSeq: 3 },
      uiTerminologyRef: { current: "native" }, showTransientNoticeRef: { current: vi.fn() },
    } as never);
    expect(mocks.selection).toHaveBeenCalledTimes(law.input === "picker" ? 1 : 0);
    expect(mocks.read).not.toHaveBeenCalled();
    const chunkCount = Math.ceil(Buffer.byteLength(manifest, "utf8") / IMPORT_CHUNK_BYTES);
    expect(commands).toHaveLength(chunkCount);
    expect(commands.map(({ payload }) => payload).join("")).toBe(manifest);
    for (const [chunk, args] of commands.entries()) {
      expect(args).toMatchObject({ name, fileCatalog: law.schema, fileCatalogAssets: commands[0]!.fileCatalogAssets, chunk, chunkCount });
    }
    expect(readError).toBeUndefined();
    expect(observed).toEqual({ refs: ["0"], size: glb.length, holders: 2, exact: true });
    expect(terminalCount).toBe(1);
    expect(await store.holders()).toEqual(["browser:catalog-document"]);
    const reference = parseByteFileUrl(selectedReference!)!;
    expect(glb.equals(await readByteFile(reference, async hash => (await store.get(hash))?.bytes))).toBe(true);
    await store.acknowledge("browser:catalog-document");
    expect(await store.holders()).toEqual([]);
  } finally {
    vi.mocked(ownedEffectInvocationV1).mockReset();
    vi.unstubAllGlobals();
  }
});



test.each(streamedCatalogInputs.filter(row => row.input === "picker"))("the $app in-flight catalog stays pinned across an earlier archive receipt", async law => {
  const factory = streamedCatalogFactory;
  const store = browserBlobStore({ factory });
  vi.stubGlobal("indexedDB", factory);
  vi.stubGlobal("FileReader", undefined);
  try {
    const rows = '[{"url":"semio-catalog:meshes/0.glb"}]';
    const projection = law.schema === "manifest"
      ? ',"objectKinds":[{"representations":' + rows + '}]'
      : ',"representations":' + rows;
    const manifest = '{"schema":"' + law.schema + '"' + projection + ',"coordinate":-0.0,"description":"' + "ä".repeat(law.descriptionChars) + '"}';
    const name = "test.puzzle-catalog.zip";
    const glb = Buffer.alloc(law.meshBytes, 0x74);
    glb.write("glTF");
    glb.writeUInt32LE(2, 4);
    glb.writeUInt32LE(glb.length, 8);
    glb.writeUInt32LE(4, 12);
    glb.write("JSON{}  ", 16);
    glb.writeUInt32LE(glb.length - 32, 24);
    glb.write("BIN\0", 28);
    const file = new NodeFile([writeZip([{ name: "catalog.json", bytes: new TextEncoder().encode(manifest) }, { name: "meshes/0.glb", bytes: glb }])], name);
    expect(file.size).toBeGreaterThan(law.requestBytes);
    if (law.input === "picker") mocks.selection.mockResolvedValue([file]);
    const action = "importSnapshot";
    const app = {
      id: law.app, actions: [], windowKinds: [],
      commands: [{ id: action, args: [
        { id: "fileCatalog", schema: { kind: "string", options: [{ value: law.schema }] } },
        { id: "fileCatalogAssets", schema: { kind: "string" } },
      ] }],
    };
    const session = { pluginId: "puzzle", instanceId: fixture.instanceId, app, viewState: { windowId: fixture.windowId } };
    const attachment = { session, documentId: "catalog-document", persistenceBindings: [{ kind: "browser", epoch: 1 }] };
    const commands: Record<string, string | number>[] = [];
    let observed: { refs: string[]; size: number | undefined; holders: number; exact: boolean } | undefined;
    let readError: unknown;
    const saved: string[] = [];
    let selectedReference: string | undefined;
    let terminalCount = 0;
    let complete: ((result: object) => void) | undefined;
    const actor = { retained: { actions: { watchOperationCompletion: (_result: unknown, receive: (result: object) => void) => { complete = result => { terminalCount++; receive(result); }; return () => {}; } } } };
    const dispatchDirectBrowserActorCommand = vi.fn(async (_actor, invocation: { args: Record<string, string | number> }) => {
      const args = invocation.args;
      commands.push(args);
      if (Number(args.chunk) + 1 !== args.chunkCount) return { outcome: "applied" };
      try {
        const refs = JSON.parse(String(args.fileCatalogAssets));
        selectedReference = refs["0"];
        const reference = parseByteFileUrl(refs["0"]);
        if (reference !== null) {
          await visitByteFileBlobs(reference, async hash => (await store.get(hash))?.bytes, (link, bytes) => { expect(Buffer.from(blake3(bytes)).toString("hex")).toBe(link.hash); saved.push(link.hash); });
          expect(await store.hold("browser:catalog-document", saved)).toEqual([]);
        }
        observed = {
          refs: Object.keys(refs), size: reference?.byteSize, holders: (await store.holders()).length,
          exact: reference !== null && glb.equals(await readByteFile(reference, async hash => (await store.get(hash))?.bytes)),
        };
      } catch (error) { readError = error; }
      return { outcome: "applied", started: { operationId: "42", generation: "1" } };
    });
    vi.mocked(ownedEffectInvocationV1).mockImplementation((_, command, args) => ({ command, args }) as never);
    const core = {
      openDocumentSessionsRef: { current: new Map([[attachment.documentId, attachment]]) },
      directBrowserActorForSession: () => actor, dispatchDirectBrowserActorCommand,
      documents: { browserWriteGoneV1: () => false, withSavedBrowserBlobCustodyV1: async (_key: string, _hashes: readonly string[], current: () => boolean, release: () => Promise<boolean>) => current() && release(), savedBrowserBlobHashesV1: async () => saved },
      documentTransferRef: {
        current: {
          trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress: vi.fn(), finish: vi.fn() }),
          notifyDocumentTransfer: vi.fn(),
        },
      },
    };
    const opening = applyRequestFileOpenEffect({
      loadedPlugins: [{ handle: { pluginId: session.pluginId } }], isCurrentEffectOwner: () => true,
      resolvedTargetViewState: () => session.viewState,
      effect: law.input === "drop"
        ? droppedFileImportEffectV1({ action, accept: [".zip"], maximumBytes: law.requestBytes }, [file])
        : { requestFileOpen: { accept: ".zip", readAs: "dataUrl", importAction: action, multiple: false, maxFileBytes: law.requestBytes } },
      baseSession: session, core, applyDeferredResponse: vi.fn(), effectOwner: { browserActor: {}, inputSeq: 3 },
      uiTerminologyRef: { current: "native" }, showTransientNoticeRef: { current: vi.fn() },
    } as never);
    await vi.waitFor(() => expect(complete).toBeDefined());
    await retireSavedByteFilesV1(attachment, async () => saved, () => true, acceptedCustody);
    expect((await store.holders()).length).toBe(2);
    complete!({});
    await opening;
    expect(mocks.selection).toHaveBeenCalledTimes(law.input === "picker" ? 1 : 0);
    expect(mocks.read).not.toHaveBeenCalled();
    const chunkCount = Math.ceil(Buffer.byteLength(manifest, "utf8") / IMPORT_CHUNK_BYTES);
    expect(commands).toHaveLength(chunkCount);
    expect(commands.map(({ payload }) => payload).join("")).toBe(manifest);
    for (const [chunk, args] of commands.entries()) {
      expect(args).toMatchObject({ name, fileCatalog: law.schema, fileCatalogAssets: commands[0]!.fileCatalogAssets, chunk, chunkCount });
    }
    expect(readError).toBeUndefined();
    expect(observed).toEqual({ refs: ["0"], size: glb.length, holders: 2, exact: true });
    expect(terminalCount).toBe(1);
    expect(await store.holders()).toEqual(["browser:catalog-document"]);
    const reference = parseByteFileUrl(selectedReference!)!;
    expect(glb.equals(await readByteFile(reference, async hash => (await store.get(hash))?.bytes))).toBe(true);
    await store.acknowledge("browser:catalog-document");
    expect(await store.holders()).toEqual([]);
  } finally {
    vi.mocked(ownedEffectInvocationV1).mockReset();
    vi.unstubAllGlobals();
  }
});




test.each(Object.values(catalogRefusal))("a staged 5D catalog terminal refusal releases its owner: $code", async refusal => {
  const law = streamedCatalogInputs.find(row => row.schema === "block5d.catalog.geometry.v2" && row.input === "picker")!;
  const factory = streamedCatalogFactory;
  const store = browserBlobStore({ factory });
  vi.stubGlobal("indexedDB", factory);
  vi.stubGlobal("FileReader", undefined);
  try {
    const rows = '[{"url":"semio-catalog:meshes/0.glb"}]';
    const projection = law.schema === "manifest"
      ? ',"objectKinds":[{"representations":' + rows + '}]'
      : ',"representations":' + rows;
    const manifest = '{"schema":"' + law.schema + '"' + projection + ',"coordinate":-0.0,"description":"' + "ä".repeat(law.descriptionChars) + '"}';
    const name = "test.puzzle-catalog.zip";
    const glb = Buffer.alloc(law.meshBytes, 0x74);
    glb.write("glTF");
    glb.writeUInt32LE(2, 4);
    glb.writeUInt32LE(glb.length, 8);
    glb.writeUInt32LE(4, 12);
    glb.write("JSON{}  ", 16);
    glb.writeUInt32LE(glb.length - 32, 24);
    glb.write("BIN\0", 28);
    const file = new NodeFile([writeZip([{ name: "catalog.json", bytes: new TextEncoder().encode(manifest) }, { name: "meshes/0.glb", bytes: glb }])], name);
    expect(file.size).toBeGreaterThan(law.requestBytes);
    if (law.input === "picker") mocks.selection.mockResolvedValue([file]);
    const action = "importSnapshot";
    const app = {
      id: law.app, actions: [], windowKinds: [],
      faultNotices: [{ code: refusal.code, label: { native: { en: refusal.en, de: refusal.de }, reuse: { en: refusal.en, de: refusal.de } } }],
      commands: [{ id: action, args: [
        { id: "fileCatalog", schema: { kind: "string", options: [{ value: law.schema }] } },
        { id: "fileCatalogAssets", schema: { kind: "string" } },
      ] }],
    };
    const session = { pluginId: "puzzle", instanceId: fixture.instanceId, app, viewState: { windowId: fixture.windowId } };
    const attachment = { session, documentId: "catalog-document", persistenceBindings: [{ kind: "browser", epoch: 1 }] };
    const commands: Record<string, string | number>[] = [];
    let observed: { refs: string[]; size: number | undefined; holders: number; exact: boolean } | undefined;
    let readError: unknown;
    let selectedReference: string | undefined;
    let terminalCount = 0;
    const actor = { retained: { actions: { watchOperationCompletion: (_result: unknown, receive: (result: object) => void) => { queueMicrotask(() => { terminalCount++; receive({ fault: JSON.stringify({origin:"app", code:refusal.code, severity:"error", message:refusal.code, scope:{}, retryable:false}) }); }); return () => {}; } } } };
    const dispatchDirectBrowserActorCommand = vi.fn(async (_actor, invocation: { args: Record<string, string | number> }) => {
      const args = invocation.args;
      commands.push(args);
      if (Number(args.chunk) + 1 !== args.chunkCount) return { outcome: "applied" };
      try {
        const refs = JSON.parse(String(args.fileCatalogAssets));
        selectedReference = refs["0"];
        const reference = parseByteFileUrl(refs["0"]);
        observed = {
          refs: Object.keys(refs), size: reference?.byteSize, holders: (await store.holders()).length,
          exact: reference !== null && glb.equals(await readByteFile(reference, async hash => (await store.get(hash))?.bytes)),
        };
      } catch (error) { readError = error; }
      return { outcome: "applied", started: { operationId: "42", generation: "1" } };
    });
    vi.mocked(ownedEffectInvocationV1).mockImplementation((_, command, args) => ({ command, args }) as never);
    const core = {
      openDocumentSessionsRef: { current: new Map([[attachment.documentId, attachment]]) },
      directBrowserActorForSession: () => actor, dispatchDirectBrowserActorCommand,
      documentTransferRef: {
        current: {
          trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress: vi.fn(), finish: vi.fn() }),
          notifyDocumentTransfer: vi.fn(),
        },
      },
    };
    const notice = vi.fn();
    await applyRequestFileOpenEffect({
      loadedPlugins: [{ handle: { pluginId: session.pluginId } }], isCurrentEffectOwner: () => true,
      resolvedTargetViewState: () => session.viewState,
      effect: law.input === "drop"
        ? droppedFileImportEffectV1({ action, accept: [".zip"], maximumBytes: law.requestBytes }, [file])
        : { requestFileOpen: { accept: ".zip", readAs: "dataUrl", importAction: action, multiple: false, maxFileBytes: law.requestBytes } },
      baseSession: session, core, applyDeferredResponse: vi.fn(), effectOwner: { browserActor: {}, inputSeq: 3 },
      uiTerminologyRef: { current: "native" }, showTransientNoticeRef: { current: notice },
    } as never);
    expect(mocks.selection).toHaveBeenCalledTimes(law.input === "picker" ? 1 : 0);
    expect(mocks.read).not.toHaveBeenCalled();
    const chunkCount = Math.ceil(Buffer.byteLength(manifest, "utf8") / IMPORT_CHUNK_BYTES);
    expect(commands).toHaveLength(chunkCount);
    expect(commands.map(({ payload }) => payload).join("")).toBe(manifest);
    for (const [chunk, args] of commands.entries()) {
      expect(args).toMatchObject({ name, fileCatalog: law.schema, fileCatalogAssets: commands[0]!.fileCatalogAssets, chunk, chunkCount });
    }
    expect(readError).toBeUndefined();
    expect(observed).toEqual({ refs: ["0"], size: glb.length, holders: 1, exact: true });
    expect(terminalCount).toBe(1);
    expect(await store.holders()).toEqual([]);
    expect(notice).toHaveBeenCalledWith(refusal.en, "error", refusal.code);
  } finally {
    vi.mocked(ownedEffectInvocationV1).mockReset();
    vi.unstubAllGlobals();
  }
});



test.each(terminalFault)("a sequenced guest fault retires import status while abort cleanup stays owned: $code", async (fault) => {
  const header = Promise.withResolvers<ArrayBuffer>(), head = Uint8Array.from([82,73,70,70,0,0,0,0,87,69,66,80]);
  const file = new File([head], "broken.glb", { type: "application/octet-stream" }); let sniffs = 0;
  file.slice = (_start, end) => ({ arrayBuffer: () => end === 4096 && ++sniffs > 1 ? header.promise : Promise.resolve(head.buffer) }) as unknown as Blob;
  pendingPicture.mockClear(); mocks.selection.mockResolvedValue([file]); mocks.read.mockResolvedValue([{ name: file.name, contents: "data:model/gltf-binary;base64,eA==" }]);
  vi.mocked(ownedEffectInvocationV1).mockImplementation((_, command, args) => ({ command, args }) as never);
  const watchers = new Map<string, (value: { fault?: string }) => void>(), names: string[] = [];
  const actor = { retained: { actions: { watchOperationCompletion: (result: { started: { operationId: string } }, receive: (value: { fault?: string }) => void) => { watchers.set(result.started.operationId, receive); return () => watchers.delete(result.started.operationId); } } } };
  const dispatchDirectBrowserActorCommand = vi.fn(async (_actor, invocation: { command: string }) => { names.push(invocation.command); return { outcome: "applied", started: { operationId: String(names.length), generation: "1" } }; });
  const finish = vi.fn(), notify = vi.fn(), notice = vi.fn(), handle = { pluginId: "fixture" };
  const session = { pluginId: "fixture", instanceId: 7, app: { id: "fixture", controllerId: "fixture", actions: [{ id: "importPickBegin" }, { id: "importAbort" }], windowKinds: [], commands: [{ id: "gltfImportFiles", args: [{ id: "pictureMaximumPixels", schema: { max: 16 } }] }] }, viewState: { windowId: "scene" } };
  const core = { mobile: false, scope: { rootRef: {} }, directBrowserActorForSession: () => actor, dispatchDirectBrowserActorCommand, openDocumentSessionsRef: { current: new Map() }, onActionRef: { current: vi.fn(async () => ({ kind: "applied" })) }, documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: new AbortController().signal, cancel: () => {}, progress: vi.fn(), finish }), notifyDocumentTransfer: notify } } };
  const open = applyRequestFileOpenEffect({ originWindow: "scene", loadedPlugins: [{ handle }], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState, effect: { requestFileOpen: { accept: ".glb", readAs: "dataUrl", importAction: "gltfImportFiles", multiple: false, maxFileBytes: 1024 } }, baseSession: session, core, applyDeferredResponse: vi.fn(), effectOwner: { browserActor: {}, inputSeq: 3 }, uiTerminologyRef: { current: "native" }, showTransientNoticeRef: { current: notice } } as never);
  let settled = false; void open.then(() => { settled = true; });
  try {
    await vi.waitFor(() => expect(watchers.has("1")).toBe(true)); watchers.get("1")!({});
    await vi.waitFor(() => expect(watchers.has("2")).toBe(true));
    watchers.get("2")!({ fault: JSON.stringify({ code: fault.code, message: fault.message }) });
    await vi.waitFor(() => expect(watchers.has("3")).toBe(true));
    expect(names).toEqual(["importPickBegin", "gltfImportFiles", "importAbort"]);
    expect(finish).toHaveBeenCalledOnce(); expect(settled).toBe(false); expect(notice).toHaveBeenCalledOnce();
    expect(notice).toHaveBeenCalledWith(expect.stringContaining(fault.expected), "error", fault.code); expect(sniffs).toBe(2);
    header.resolve(head.buffer); await Promise.resolve(); await Promise.resolve(); expect(pendingPicture).not.toHaveBeenCalled();
    watchers.get("3")!({}); await open; expect(finish).toHaveBeenCalledOnce(); expect(notice).toHaveBeenCalledOnce();
  } finally { header.resolve(head.buffer); for (const receive of watchers.values()) receive({}); await open.catch(() => {}); }
});

test("a newer document-set open retires the earlier read while an add can still land", async () => {
  const started = Promise.withResolvers<void>();
  const resume = Promise.withResolvers<void>();
  const sent: {name: string; mode?: string}[] = [];
  let oldSignal: AbortSignal | undefined;
  mocks.read.mockImplementation(async (files: {name: string}[], _readAs, _limit, control) => {
    if (files[0]!.name === "older.gltf") {
      oldSignal = control.signal;
      started.resolve();
      await resume.promise;
    }
    return files.map(({name}) => ({name, contents: "data:application/octet-stream;base64,QQ=="}));
  });
  vi.mocked(ownedEffectInvocationV1).mockImplementation((_, command, args) => ({ command, args }) as never);
  const handle = {pluginId: fixture.pluginId};
  const action = {id: "gltfImportFiles", args: [
    {id: "fileDropSet", schema: {max: 1024}},
    {id: "fileDropSetDocuments", schema: {options: [{value: ".gltf"}, {value: ".glb"}]}},
  ]};
  const session = {pluginId: fixture.pluginId, instanceId: fixture.instanceId, app: {id: "gltf", actions: [], modes: [{commands: [action]}], windowKinds: []}, viewState: {windowId: fixture.windowId}};
  const actor = {};
  const notify = vi.fn();
  const core = {
    directBrowserActorForSession: () => actor,
    dispatchDirectBrowserActorCommand: async (_actor: unknown, invocation: {args: {name: string; mode?: string}}) => {
      const {name, mode} = invocation.args;
      sent.push({name, mode});
      return {outcome: "applied"};
    },
    openDocumentSessionsRef: {current: new Map()},
    documentTransferRef: {current: {notifyDocumentTransfer: notify, trackDocumentTransfer: () => ({signal: new AbortController().signal, progress: vi.fn(), finish: vi.fn()})}},
  };
  const open = (name: string, inputSeq: number, mode?: string) => {
    const file = new NodeFile(["a"], name) as unknown as File;
    const effect = name === "newer.gltf"
      ? droppedFileImportEffectV1({action: action.id, accept: [".gltf"], maximumBytes: 1024}, [file])
      : {requestFileOpen: {accept: ".gltf,.glb", readAs: "dataUrl", importAction: action.id, multiple: true, maxFileBytes: 1024, args: {mode}}};
    if (name !== "newer.gltf") mocks.selection.mockResolvedValueOnce([file]);
    return applyRequestFileOpenEffect({loadedPlugins: [{handle}], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState,
      effect, baseSession: session, core, applyDeferredResponse: vi.fn(), effectOwner: {browserActor: {}, inputSeq},
      uiTerminologyRef: {current: "native"}, showTransientNoticeRef: {current: vi.fn()},
    } as never);
  };
  const older = open("older.gltf", 20, "open");
  await started.promise;
  await open("add.glb", 21, "add");
  expect(oldSignal?.aborted).toBe(false);
  await open("newer.gltf", 22);
  try {
    expect(oldSignal?.aborted).toBe(true);
  } finally {
    resume.resolve();
    await older;
  }
  expect(sent).toEqual([{name: "add.glb", mode: "add"}, {name: "newer.gltf", mode: undefined}]);
  expect(notify).not.toHaveBeenCalledWith("import-cancelled", "older.gltf", "info");
});

test("a superseded local document open cancels an operation admitted after retirement", async () => {
  const dispatched = Promise.withResolvers<void>();
  const admit = Promise.withResolvers<void>();
  mocks.gate.mockImplementationOnce(() => { dispatched.resolve(); return admit.promise; });
  mocks.response = {output: {operationId: fixture.operationId, generation: fixture.generation}};
  mocks.read.mockImplementation(async (files: {name: string}[]) => files.map(({name}) => ({name, contents: "data:application/octet-stream;base64,QQ=="})));
  const handle = {pluginId: fixture.pluginId, subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {}};
  const action = {id: "gltfImportFiles", args: [{id: "fileDropSet", schema: {max: 1024}}, {id: "fileDropSetDocuments", schema: {options: [{value: ".gltf"}]}}]};
  const session = {pluginId: fixture.pluginId, instanceId: fixture.instanceId, app: {id: "gltf", controllerId: "gltf", actions: [], commands: [action], windowKinds: []}, viewState: {windowId: fixture.windowId}};
  const cancel = Promise.withResolvers<void>();
  const terminal = Promise.withResolvers<{instanceId: number; operation: bigint}>();
  const onAction = vi.fn(async () => { cancel.resolve(); return {kind: "applied"}; });
  const core = {sessionWorkRef: {current: createSessionWorkLedgerV1()}, operationRevealDelay: 1, openDocumentSessionsRef: {current: new Map()},
    onActionRef: {current: onAction}, awaitOperationSettle: vi.fn().mockReturnValueOnce(terminal.promise).mockResolvedValue(null),
    documentTransferRef: {current: {notifyDocumentTransfer: vi.fn(), trackDocumentTransfer: () => ({signal: new AbortController().signal, progress: vi.fn(), finish: vi.fn()})}},
  };
  const open = (file: File, inputSeq: number) => applyRequestFileOpenEffect({loadedPlugins: [{handle}], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState,
    effect: droppedFileImportEffectV1({action: action.id, accept: [".gltf"], maximumBytes: 1024}, [file]), baseSession: session, core, applyDeferredResponse: vi.fn(),
    effectOwner: {plugin: handle, session, inputSeq}, uiTerminologyRef: {current: "native"}, showTransientNoticeRef: {current: vi.fn()},
  } as never);
  const old = open(new NodeFile(["a"], "older.gltf") as unknown as File, 30);
  await dispatched.promise;
  mocks.response = {output: {operationId: fixture.operationId, generation: fixture.generation}};
  const latest = open(new NodeFile(["b"], "newer.gltf") as unknown as File, 31);
  admit.resolve();
  await cancel.promise;
  try {
    expect(mocks.dispatch.mock.calls.map(([, args]) => args.name)).toEqual(["older.gltf"]);
  } finally {
    terminal.resolve({instanceId: fixture.instanceId, operation: BigInt(fixture.operationId)});
  }
  await Promise.all([old, latest]);
  expect(onAction).toHaveBeenCalledOnce();
  expect(onAction).toHaveBeenCalledWith(
    expect.objectContaining({action: "cancelTypedOperation", args: {operationId: fixture.operationHex, generation: fixture.generationHex}}),
    undefined, false, undefined, expect.objectContaining({inputSeq: 30}),
  );
  expect(mocks.dispatch.mock.calls.map(([, args]) => args.name)).toEqual(["older.gltf", "newer.gltf"]);
});

test.each(fixture.documentSetLimit)("document set admission $name", async ({ files, maximumBytes, perFileBytes, readLimit, accepted }) => {
  const values = files.map(({ name, bytes }) => new File([new Uint8Array(bytes)], name));
  mocks.selection.mockResolvedValueOnce(values);
  const { readSelectedFilesBoundedV1 } = await vi.importActual<typeof import("../../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts")>(
    "../../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts",
  );
  mocks.read.mockImplementation(readSelectedFilesBoundedV1);
  const handle = {pluginId: fixture.pluginId};
  const action = {id: "gltfImportFiles", args: [{id: "fileDropSet", schema: {max: maximumBytes}}, {id: "fileDropSetDocuments", schema: {options: [{value: ".gltf"}]}}]};
  const session = {pluginId: fixture.pluginId, instanceId: fixture.instanceId, app: {id: "gltf", actions: [], commands: [action], windowKinds: []}, viewState: {windowId: fixture.windowId}};
  const actor = {};
  const notify = vi.fn();
  const dispatch = vi.fn(async () => ({outcome: "applied"}));
  const core = {directBrowserActorForSession: () => actor, dispatchDirectBrowserActorCommand: dispatch, openDocumentSessionsRef: {current: new Map()},
    documentTransferRef: {current: {notifyDocumentTransfer: notify, trackDocumentTransfer: () => ({signal: new AbortController().signal, progress: vi.fn(), finish: vi.fn()})}},
  };
  vi.mocked(ownedEffectInvocationV1).mockImplementation((_, command, args) => ({command, args}) as never);
  await applyRequestFileOpenEffect({loadedPlugins: [{handle}], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState,
    effect: {requestFileOpen: {accept: ".gltf,.bin", readAs: "dataUrl", importAction: action.id, multiple: true, ...(perFileBytes === undefined ? {} : { maxFileBytes: perFileBytes })}},
    baseSession: session, core, applyDeferredResponse: vi.fn(), effectOwner: {browserActor: {}, inputSeq: 32},
    uiTerminologyRef: {current: "native"}, showTransientNoticeRef: {current: vi.fn()},
  } as never);
  if (accepted) {
    expect(mocks.read).toHaveBeenCalledOnce();
    expect(mocks.read).toHaveBeenCalledWith(values, "dataUrl", readLimit, expect.anything());
    expect(dispatch).toHaveBeenCalledTimes(files.length);
    for (const [index, { name, bytes }] of files.entries()) {
      const payload = `data:application/octet-stream;base64,${Buffer.alloc(bytes).toString("base64")}`;
      expect(dispatch).toHaveBeenNthCalledWith(index + 1, actor, expect.objectContaining({
        args: expect.objectContaining({ name, payload }),
      }), expect.anything(), 32, expect.any(Boolean));
    }
    expect(notify).not.toHaveBeenCalled();
  } else {
    expect(mocks.read).not.toHaveBeenCalled();
    expect(dispatch).not.toHaveBeenCalled();
    expect(notify).toHaveBeenCalledWith("import-size-limit", "scene.gltf, scene.bin", "error", {maximumBytes});
  }
});

test.each(["file set", "fragmented file"] as const)("superseding a partially sent %s retires its native staging before the next dispatch", async (scenario) => {
  const firstInFlight = Promise.withResolvers<void>();
  const finishFirst = Promise.withResolvers<void>();
  const old = ["old.gltf", "old.bin"];
  const calls: string[] = [];
  const controls: {importRun?: string; importAction?: string}[] = [];
  const chunkRuns: (string | undefined)[] = [];
  const multipart = scenario === "fragmented file";
  let receiveAbort: (() => void) | undefined;
  let draining = false;
  mocks.read.mockImplementation(async (files: {name: string}[]) => files.map(({name}) => ({
    name, contents: "data:application/octet-stream;base64," + (multipart && name === old[0] ? "A".repeat(IMPORT_CHUNK_BYTES) : "QQ=="),
  })));
  vi.mocked(ownedEffectInvocationV1).mockImplementation((_, command, args) => ({command, args}) as never);
  const handle = {pluginId: fixture.pluginId};
  const action = {id: "gltfImportFiles", args: [{id: "fileDropSet", schema: {max: 1024}}, {id: "fileDropSetDocuments", schema: {options: [{value: ".gltf"}]}}]};
  const session = {pluginId: fixture.pluginId, instanceId: fixture.instanceId, app: {id: "gltf", actions: [{id: "importAbort"}], commands: [action], windowKinds: []}, viewState: {windowId: fixture.windowId}};
  const actor = {retained: {actions: {watchOperationCompletion: (_: unknown, receive: (result: object) => void) => {
    receiveAbort = () => receive({});
    if (draining) receiveAbort();
    return () => { receiveAbort = undefined; };
  }}}};
  const notify = vi.fn();
  const core = {directBrowserActorForSession: () => actor, openDocumentSessionsRef: {current: new Map()},
    dispatchDirectBrowserActorCommand: async (_: unknown, invocation: {command: string; args: {name?: string; importRun?: string; importAction?: string}}) => {
      const current = invocation.args.name ?? invocation.command;
      calls.push(current);
      if (current === "beginFileImportStaging" || current === "cancelFileImportStaging") controls.push(invocation.args);
      if (current === old[0]) {
        chunkRuns.push(invocation.args.importRun);
        firstInFlight.resolve();
        await finishFirst.promise;
      }
      return current === "importAbort"
        ? {outcome: "applied", started: {operationId: fixture.operationId, generation: fixture.generation}}
        : {outcome: "applied"};
    },
    documentTransferRef: {current: {notifyDocumentTransfer: notify, trackDocumentTransfer: () => ({signal: new AbortController().signal, progress: vi.fn(), finish: vi.fn()})}},
  };
  const open = (names: string[], inputSeq: number) => {
    const files = names.map(name => new NodeFile(["a"], name) as unknown as File);
    return applyRequestFileOpenEffect({loadedPlugins: [{handle}], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState,
      effect: droppedFileImportEffectV1({action: action.id, accept: [".gltf", ".bin"], maximumBytes: 1024}, files), baseSession: session, core,
      applyDeferredResponse: vi.fn(), effectOwner: {browserActor: {}, inputSeq}, uiTerminologyRef: {current: "native"}, showTransientNoticeRef: {current: vi.fn()},
    } as never);
  };
  const earlier = open(old, 40);
  await firstInFlight.promise;
  const newer = open(["replacement.gltf"], 41);
  try {
    await vi.waitFor(() => expect(mocks.read).toHaveBeenCalledTimes(2));
    finishFirst.resolve();
    await vi.waitFor(() => expect(receiveAbort).toBeDefined());
    const before = multipart ? ["beginFileImportStaging", "old.gltf", "cancelFileImportStaging", "importAbort"] : ["old.gltf", "importAbort"];
    expect(calls).toEqual(before);
    if (multipart) {
      expect(controls).toEqual([
        { importRun: expect.stringMatching(/^[a-z0-9._:-]+$/iu), importAction: "gltfImportFiles" },
        controls[0],
      ]);
      expect(chunkRuns).toEqual([controls[0]?.importRun]);
    } else {
      expect(chunkRuns).toEqual([undefined]);
    }
    receiveAbort!();
    await Promise.all([earlier, newer]);
    expect(calls).toEqual([...before, "replacement.gltf"]);
    expect(notify).not.toHaveBeenCalledWith("import-cancelled", "old.gltf", "info");
  } finally {
    draining = true;
    finishFirst.resolve();
    receiveAbort?.();
    await Promise.allSettled([earlier, newer]);
  }
});

test("local file staging uses the original owner through superseded cleanup", async () => {
  const started = Promise.withResolvers<void>();
  const resume = Promise.withResolvers<void>();
  const calls: { action: string; args: { name?: string; importRun?: string; importAction?: string } }[] = [];
  mocks.dispatch.mockImplementation((action, args) => { calls.push({ action, args }); });
  const heldName = "held.gltf";
  mocks.gate.mockImplementation(async () => {
    if (calls.at(-1)?.args.name === heldName) {
      started.resolve();
      await resume.promise;
    }
  });
  mocks.response = {output: {}} as typeof mocks.response;
  mocks.read.mockImplementation(async (files: {name: string}[]) => files.map(({name}) => ({
    name, contents: "data:application/octet-stream;base64," + (name === heldName ? "A".repeat(IMPORT_CHUNK_BYTES) : "QQ=="),
  })));
  const handle = {pluginId: fixture.pluginId, subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {}};
  const action = {id: "gltfImportFiles", args: [{id: "fileDropSet", schema: {max: 1024}}, {id: "fileDropSetDocuments", schema: {options: [{value: ".gltf"}]}}]};
  const session = {pluginId: fixture.pluginId, instanceId: fixture.instanceId, app: {id: "gltf", actions: [{id: "importAbort"}], commands: [action], windowKinds: []}, viewState: {windowId: fixture.windowId}};
  const core = {sessionWorkRef: {current: createSessionWorkLedgerV1()}, operationRevealDelay: 1, openDocumentSessionsRef: {current: new Map()},
    documentTransferRef: {current: {notifyDocumentTransfer: vi.fn(), trackDocumentTransfer: () => ({signal: new AbortController().signal, progress: vi.fn(), finish: vi.fn()})}},
  };
  const open = (name: string, inputSeq: number) => applyRequestFileOpenEffect({loadedPlugins: [{handle}], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState,
    effect: droppedFileImportEffectV1({action: action.id, accept: [".gltf"], maximumBytes: 1024}, [new NodeFile(["a"], name) as unknown as File]),
    baseSession: session, core, applyDeferredResponse: vi.fn(), effectOwner: {plugin: handle, session, inputSeq},
    uiTerminologyRef: {current: "native"}, showTransientNoticeRef: {current: vi.fn()},
  } as never);
  const old = open(heldName, 50);
  await started.promise;
  const latest = open("latest.gltf", 51);
  try { await vi.waitFor(() => expect(mocks.read).toHaveBeenCalledTimes(2)); }
  finally { resume.resolve(); await Promise.all([old, latest]); }
  expect(calls.map(({action, args}) => args.name ?? action)).toEqual([
    "beginFileImportStaging", heldName, "cancelFileImportStaging", "importAbort", "latest.gltf",
  ]);
  expect(calls[0]?.args.importRun).toEqual(expect.stringMatching(/^[0-9-]+$/u));
  expect(calls[1]?.args.importRun).toBe(calls[0]?.args.importRun);
  expect(calls[2]?.args).toEqual(calls[0]?.args);
});

test.each(fixture.documentSetTerminal.cases)("local document sets wait for the prior member to be $terminal", async ({code, commands, settlements, notices}) => {
  const operation = {operationId: fixture.operationId, generation: fixture.generation};
  const calls: string[] = [];
  mocks.dispatch.mockImplementation((action, args) => {
    calls.push(args.name ?? action);
    mocks.response = {output: action === "gltfImportFiles" ? operation : {}} as typeof mocks.response;
  });
  mocks.read.mockImplementation(async (files: {name: string}[]) => files.map(({name}) => ({name, contents: "data:application/octet-stream;base64,QQ=="})));
  const handle = {pluginId: fixture.pluginId, subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {}};
  const action = {id: "gltfImportFiles", args: [{id: "fileDropSet", schema: {max: 1024}}, {id: "fileDropSetDocuments", schema: {options: [{value: ".gltf"}]}}]};
  const session = {pluginId: fixture.pluginId, instanceId: fixture.instanceId, app: {id: "gltf", actions: [{id: "importAbort"}], commands: [action], windowKinds: []}, viewState: {windowId: fixture.windowId}};
  const notify = vi.fn();
  const completion = {instanceId: fixture.instanceId, operation: BigInt(fixture.operationId)};
  const first = Promise.withResolvers<typeof completion & {fault?: {fault: {code: string}}}>();
  const awaitOperationSettle = vi.fn(async () => completion).mockImplementationOnce(() => first.promise);
  const core = {sessionWorkRef: {current: createSessionWorkLedgerV1()}, operationRevealDelay: 1, openDocumentSessionsRef: {current: new Map()},
    awaitOperationSettle, documentTransferRef: {current: {notifyDocumentTransfer: notify, trackDocumentTransfer: () => ({signal: new AbortController().signal, progress: vi.fn(), finish: vi.fn()})}},
  };
  const {names} = fixture.documentSetTerminal;
  const files = names.map(name => new NodeFile(["a"], name) as unknown as File);
  const applying = applyRequestFileOpenEffect({loadedPlugins: [{handle}], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState,
    effect: droppedFileImportEffectV1({action: action.id, accept: [".gltf", ".bin"], maximumBytes: 1024}, files), baseSession: session, core,
    applyDeferredResponse: vi.fn(), effectOwner: {plugin: handle, session, inputSeq: 90},
    uiTerminologyRef: {current: "native"}, showTransientNoticeRef: {current: vi.fn()},
  } as never);
  try {
    await vi.waitFor(() => expect(awaitOperationSettle).toHaveBeenCalledOnce());
    expect(calls).toEqual(names.slice(0, 1));
  } finally {
    first.resolve(code === null ? completion : {...completion, fault: {fault: {code}}});
    await applying;
  }
  expect(calls).toEqual(commands);
  expect(awaitOperationSettle).toHaveBeenCalledTimes(settlements);
  expect(notify.mock.calls).toEqual(notices);
});


test("a normalized dropped GLB preview belongs to its import and retires on cancel", async () => {
  const positions = new Uint8Array(intakeGlb.trianglePositions.length * 4);
  const buffer = new DataView(positions.buffer);
  intakeGlb.trianglePositions.forEach((value, index) => buffer.setFloat32(index * 4, value, true));
  const triangle = writeGlbBlob({
    asset: { version: intakeGlb.assetVersion },
    buffers: [{ byteLength: positions.length }],
    bufferViews: [{ buffer: 0, byteLength: positions.length }],
    accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: [0, 0, 0], max: [1, 1, 0] }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0 } }] }],
    nodes: [{ mesh: 0 }],
    scenes: [{ nodes: [0] }],
    scene: 0,
  }, [positions]);
  const file = new File([triangle], "part.glb", { type: "model/gltf-binary" });
  await verifyModelGlbPreviewV1(file, new AbortController().signal);
  mocks.response = { output: { operationId: fixture.operationId, generation: fixture.generation } };
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  mocks.read.mockImplementation(async () => { await held; return [{ name: file.name, contents: "data:model" }]; });
  const controller = new AbortController(), clear = vi.fn(), show = vi.fn(() => clear), shell = {};
  const handle = { pluginId: "studio", subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {} };
  const session = { pluginId: "studio", instanceId: 1, app: { id: "studio", controllerId: "studio", actions: [], windowKinds: [], commands: [{ id: "importModel", args: [{ id: "fileReferenceAbove", schema: { max: 4096 } }, { id: "fileModelAsGlb" }] }] }, viewState: { windowId: "scene" } };
  const effectOwner = { inputSeq: 3, plugin: handle, session, source: { document: { runtimeKey: "document-a" } } };
  const awaitOperationSettle = vi.fn(async () => ({ instanceId: session.instanceId, operation: BigInt(fixture.operationId) }));
  const core = { scope: { rootRef: shell }, awaitOperationSettle, sessionWorkRef: { current: createSessionWorkLedgerV1() }, openDocumentSessionsRef: { current: new Map() }, documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: controller.signal, cancel: () => controller.abort(), progress: vi.fn(), finish: vi.fn() }), notifyDocumentTransfer: vi.fn() } } };
  const effect = droppedFileImportEffectV1({ action: "importModel", accept: [".glb"], maximumBytes: 4096 }, [file as unknown as File]);
  const operation = applyRequestFileOpenEffect({ originWindow: "scene", loadedPlugins: [{ handle }], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState, effect, baseSession: session, core, applyDeferredResponse: vi.fn(async () => {}), effectOwner, showPendingMesh: show } as never);
  try {
    await vi.waitFor(() => expect(show).toHaveBeenCalledOnce());
    expect(show).toHaveBeenCalledWith({ shell, plugin: "studio", app: "studio", instance: 1, window: "scene", document: "document-a" }, file);
    controller.abort();
    expect(clear).toHaveBeenCalledOnce();
    expect(awaitOperationSettle).not.toHaveBeenCalled();
  } finally { release(); await operation; }
  expect(clear).toHaveBeenCalledOnce();
});
