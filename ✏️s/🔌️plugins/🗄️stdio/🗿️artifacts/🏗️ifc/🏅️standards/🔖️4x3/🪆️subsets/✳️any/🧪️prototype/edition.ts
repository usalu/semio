import { readPart21Header, writePart21, type Part21Value } from "../../../../../../../📇️registry/🧬️contract/📐️part21/🟦️.ts";
import type { IfcExchangeDiagnostic, IfcTriangleMesh } from "../🚪️io/geometry.ts";
import { IfcUtf8Error, type IfcIoControl } from "../🚪️io/control.ts";
import type { SpatialIndex } from "./spatial-index.ts";

declare const IFC_WORKER_VERSION: string;

export type EarlierIfcEdition = "IFC4" | "IFC2X3";
export type IfcEdition = EarlierIfcEdition | "IFC4X3_ADD2";
export type EditionEntity = { id: bigint; globalId?: string; typeName: string; name: string | undefined; editable: boolean; optional: boolean; description?: string; descriptionEditable: boolean; descriptionOptional: boolean; objectType?: string; objectTypeEditable: boolean; tag?: string; tagEditable: boolean; longName?: string; longNameEditable: boolean };
export type EditionPreview = { entities: EditionEntity[]; meshes: IfcTriangleMesh[]; findings: IfcExchangeDiagnostic[]; limited: boolean; fileName?: string; metresPerUnit?: number };
export type EditionEdit = { kind: "set"; id: bigint; value: string | null } | { kind: "setDescription"; id: bigint; value: string | null } | { kind: "setObjectType"; id: bigint; value: string | null } | { kind: "setTag"; id: bigint; value: string | null } | { kind: "setLongName"; id: bigint; value: string | null } | { kind: "setFileName"; value: string } | { kind: "undo" } | { kind: "redo" };
export type EditionEditState = { revision: string; canUndo: boolean; canRedo: boolean };
export type EditionChange = { id: bigint; value: string | null; field?: "description" | "objectType" | "tag" | "longName" } | { kind: "header"; field: "fileName"; value: string };
export type EditionRequest =
  | { kind: "detect-ready" }
  | { kind: "detect"; source: Blob }
  | { kind: "open"; edition: EarlierIfcEdition; source: Blob; preview: boolean; replay: EditionEdit[] }
  | { kind: "edit"; revision: string; edit: EditionEdit }
  | { kind: "export"; revision: string }
  | { kind: "spatial"; revision: string };
export type EditionMessage =
  | { kind: "detect-ready" }
  | { kind: "detected"; edition: IfcEdition }
  | { kind: "detect-error"; reason: IfcEditionDetectReason; detail: string }
  | { kind: "progress"; phase: string; completed: number; total: number }
  | { kind: "opened"; preview?: EditionPreview; state: EditionEditState }
  | { kind: "edited"; change: EditionChange; state: EditionEditState }
  | { kind: "exported"; file: Blob }
  | { kind: "spatial"; index: SpatialIndex }
  | { kind: "error"; message: string; encoding?: boolean };
type EditionResponse = Exclude<EditionMessage, { kind: "progress" | "error" }>;

export function isIfcEdition(value: string): value is IfcEdition {
  return value === "IFC4X3_ADD2" || value === "IFC4" || value === "IFC2X3";
}

/** 📄 Create an empty, edition-specific working document with the canonical Part-21 writer. */
export function createBlankIfc(edition: IfcEdition, created: Date): string {
  const text = (value: string): Part21Value => ({ kind: "string", value });
  const list = (value: string): Part21Value => ({ kind: "aggregate", value: [text(value)] });
  return writePart21({
    header: {
      fileDescription: [list(""), text("2;1")],
      fileName: [text("model.ifc"), text(created.toISOString()), list(""), list(""), text(""), text("semio"), text("")],
      fileSchema: [list(edition)],
    },
    instances: [],
  });
}

/** 🧭 Select an IFC edition only from the actual Part-21 header record. */
export function detectIfcEdition(source: string, progress?: (work:number,budget:number)=>boolean): IfcEdition {
  const { fileSchema } = readPart21Header(source, { maxInputLength: Math.max(source.length, 1), maxWork: 1_000_000, progress });
  const names = fileSchema[0];
  if (fileSchema.length === 1 && names?.kind === "aggregate" && names.value.length === 1 && names.value[0]?.kind === "string") {
    const schema = names.value[0].value;
    if (isIfcEdition(schema)) return schema;
  }
  throw new Error("Unsupported or ambiguous FILE_SCHEMA");
}

/** 🧵 Own a cancellable edition worker and retain only acknowledged sparse commands for recovery. */
export class EditionSession {
  readonly #edition: EarlierIfcEdition;
  readonly #original: Blob;
  readonly #edits: EditionEdit[] = [];
  #worker: Worker | undefined;
  #state: EditionEditState | undefined;

  constructor(edition: EarlierIfcEdition, original: Blob, replay: readonly EditionEdit[] = []) {
    this.#edition = edition;
    this.#original = original;
    this.#edits.push(...replay.map(edit => ({ ...edit })));
  }

  get canUndo(): boolean { return this.#state?.canUndo ?? false; }
  get canRedo(): boolean { return this.#state?.canRedo ?? false; }

  draftCommands(): EditionEdit[] { return this.#edits.map(edit => ({ ...edit })); }

  close(): void {
    this.#worker?.terminate();
    this.#worker = undefined;
  }

  async open(control: IfcIoControl): Promise<EditionPreview> {
    const response = await this.#connect(true, control);
    if (!response.preview) throw new Error("Missing IFC preview");
    return response.preview;
  }

  async edit(edit: EditionEdit, control: IfcIoControl): Promise<EditionChange> {
    if (this.#edits.length >= 16_384) throw new Error("IFC edit history limit reached");
    await this.#resume(control);
    const response = await this.#request({ kind: "edit", revision: this.#state!.revision, edit }, control);
    if (response.kind !== "edited") throw new Error("Missing IFC edit acknowledgement");
    this.#edits.push(edit);
    this.#state = response.state;
    return response.change;
  }

  /** 🗂️ Lazily read revision-fenced hierarchy from the recoverable edition worker. */
  async readSpatial(control: IfcIoControl): Promise<SpatialIndex> {
    await this.#resume(control);
    const response = await this.#request({ kind: "spatial", revision: this.#state!.revision }, control);
    if (response.kind !== "spatial") throw new Error("Missing IFC hierarchy");
    return response.index;
  }

  async save(control: IfcIoControl): Promise<Blob> {
    control.signal?.throwIfAborted();
    if (!this.canUndo) return this.#original;
    await this.#resume(control);
    const response = await this.#request({ kind: "export", revision: this.#state!.revision }, control);
    if (response.kind !== "exported") throw new Error("Missing IFC export");
    return response.file;
  }

  async #resume(control: IfcIoControl): Promise<void> {
    if (!this.#worker) await this.#connect(false, control);
  }

  async #connect(preview: boolean, control: IfcIoControl): Promise<Extract<EditionResponse, { kind: "opened" }>> {
    this.close();
    const url = new URL("./edition-worker.js", import.meta.url);
    if (typeof IFC_WORKER_VERSION === "string") url.searchParams.set("v", IFC_WORKER_VERSION);
    this.#worker = new Worker(url, { type: "module" });
    try {
      const response = await this.#request({ kind: "open", edition: this.#edition, source: this.#original, preview, replay: this.#edits }, control);
      if (response.kind !== "opened") throw new Error("Invalid IFC worker response");
      this.#state = response.state;
      return response;
    } catch (failure) {
      this.close();
      throw failure;
    }
  }

  #request(request: EditionRequest, control: IfcIoControl): Promise<EditionResponse> {
    return new Promise((resolve, reject) => {
      control.signal?.throwIfAborted();
      const worker = this.#worker!;
      const dispose = () => {
        control.signal?.removeEventListener("abort", cancel);
        worker.onmessage = null;
        worker.onerror = null;
        worker.onmessageerror = null;
      };
      const fail = (failure: unknown) => {
        dispose();
        this.close();
        reject(failure);
      };
      const cancel = () => fail(control.signal?.reason);
      control.signal?.addEventListener("abort", cancel, { once: true });
      worker.onmessage = ({ data }: MessageEvent<EditionMessage>) => {
        if (data.kind === "progress") {
          try { control.progress?.(data); }
          catch (failure) { fail(failure); }
          return;
        }
        dispose();
        if (data.kind === "error") reject(data.encoding ? new IfcUtf8Error() : new Error(data.message));
        else resolve(data);
      };
      worker.onerror = event => fail(new Error(event.message || "IFC preview worker failed"));
      worker.onmessageerror = () => fail(new Error("IFC preview worker could not transfer the model"));
      try { worker.postMessage(request); }
      catch (failure) { fail(failure); }
    });
  }
}

export interface IfcProbeControl {signal?:AbortSignal;progress?:(completed:number,total:number)=>void;maxPrefix?:number}

/** 🧭 Probe source prefixes with the existing complete header parser. */
export async function probeIfcEdition<T>(source:Blob,detect:(text:string)=>T,control:IfcProbeControl={}):Promise<T>{
 if(!Number.isSafeInteger(source.size)||source.size<0)throw new Error("ifc.edition.source-size");
 const size=source.size,limit=Math.min(size,control.maxPrefix??size);if(!Number.isSafeInteger(limit)||limit<0)throw new Error("ifc.edition.prefix-limit");let end=Math.min(limit,65536),last:unknown;
 for(;;){
  control.signal?.throwIfAborted();
  const bytes=new Uint8Array(await source.slice(0,end).arrayBuffer());
  control.signal?.throwIfAborted();control.progress?.(end,size);control.signal?.throwIfAborted();
  let text:string;
  try{text=new TextDecoder("utf-8",{fatal:true}).decode(bytes,{stream:end<size});}
  catch(failure){if(failure instanceof TypeError)throw new IfcUtf8Error();throw failure;}
  try{const result=detect(text);control.signal?.throwIfAborted();return result;}
  catch(failure){
   last=failure;control.signal?.throwIfAborted();
   if(!(failure instanceof Error))throw failure;
   if(failure.message==="part21: work limit"||failure.message==="Unsupported or ambiguous FILE_SCHEMA")throw failure;
   const offset=/ at (\d+)$/u.exec(failure.message);
   if(end===size||offset && Number(offset[1])<text.length-16)throw failure;
  }
  if(end===limit&&limit<size)throw new IfcWorkerUnavailableError("IFC header exceeds local worker fallback limit");
  await new Promise<void>(resolve=>setTimeout(resolve,0));control.signal?.throwIfAborted();
  const next=Math.min(limit,Math.max(end+1,end*2));if(next===end)throw last;end=next;
 }
}

export type IfcEditionDetectReason = "malformed" | "work-limit" | "unsupported" | "encoding";
export class IfcEditionDetectError extends Error {
 constructor(readonly reason:IfcEditionDetectReason,detail:string){super(detail);this.name="IfcEditionDetectError";}
}
class IfcWorkerStartupError extends Error {}
/** 🚫 The IFC worker could not start and a supported bounded fallback was unavailable. */
export class IfcWorkerUnavailableError extends Error {
 readonly reason = "unavailable";
 constructor(detail:string){super(detail);this.name="IfcWorkerUnavailableError";}
}
/** 🧭 Classify errors from the shared Part 21 edition reader. */
export function ifcEditionFailureReason(failure:unknown):IfcEditionDetectReason {
 const detail=failure instanceof Error?failure.message:String(failure);
 return failure instanceof IfcUtf8Error?"encoding":detail==="part21: work limit"?"work-limit":detail==="Unsupported or ambiguous FILE_SCHEMA"?"unsupported":"malformed";
}
/** 🧵 Probe the source Blob in the existing disposable worker. */
export async function detectIfcEditionAsync(source:Blob,control:IfcIoControl):Promise<IfcEdition>{
 control.signal?.throwIfAborted();
 try{return await detectIfcEditionWorker(source,control);}
 catch(failure){
  if(!(failure instanceof IfcWorkerStartupError))throw failure;
  control.signal?.throwIfAborted();
  let progressFailed=false,progressFailure:unknown;
  try {
   const edition=await probeIfcEdition(source,detectIfcEdition,{signal:control.signal,maxPrefix:16384,progress:(completed,total)=>{
    try{control.progress?.({phase:"edition-detect",completed,total});}catch(error){progressFailed=true;progressFailure=error;throw error;}
   }});
   control.signal?.throwIfAborted();
   if(edition!=="IFC4X3_ADD2")throw new IfcWorkerUnavailableError("IFC worker required for this edition");
   return edition;
  }catch(error){
   if(control.signal?.aborted)throw control.signal.reason;
   if(progressFailed&&error===progressFailure)throw error;
   if(error instanceof IfcWorkerUnavailableError)throw error;
   throw new IfcEditionDetectError(ifcEditionFailureReason(error),error instanceof Error?error.message:String(error));
  }
 }
}
async function detectIfcEditionWorker(source:Blob,control:IfcIoControl):Promise<IfcEdition>{
 control.signal?.throwIfAborted();
 const url=new URL("./edition-worker.js",import.meta.url);
 if(typeof IFC_WORKER_VERSION==="string")url.searchParams.set("v",IFC_WORKER_VERSION);
 let worker:Worker;
 try { worker=new Worker(url,{type:"module"}); }
 catch(failure){throw new IfcWorkerStartupError(failure instanceof Error?failure.message:String(failure));}
 return new Promise((resolve,reject)=>{
  let done=false,ready=false;
  const dispose=()=>{control.signal?.removeEventListener("abort",cancel);worker.onmessage=null;worker.onerror=null;worker.onmessageerror=null;worker.terminate();};
  const fail=(failure:unknown)=>{if(done)return;done=true;dispose();reject(failure);};
  const cancel=()=>fail(control.signal?.reason);
  control.signal?.addEventListener("abort",cancel,{once:true});
  worker.onmessage=({data}:MessageEvent<EditionMessage>)=>{
   if(done)return;
   if(!data || typeof data!=="object"){fail(new Error("Invalid IFC edition worker response"));return;}
   if(!ready){
    if(data.kind!=="detect-ready"){fail(new Error("Invalid IFC edition worker response"));return;}
    ready=true;
    try{control.signal?.throwIfAborted();worker.postMessage({kind:"detect",source} satisfies EditionRequest);}catch(failure){fail(failure);}
    return;
   }
   if(data.kind==="progress"){try{control.progress?.(data);}catch(failure){fail(failure);}return;}
   if(data.kind==="detect-error"){fail(new IfcEditionDetectError(data.reason,data.detail));return;}
   if(data.kind==="error"){fail(new Error(data.message));return;}
   if(data.kind!=="detected"){fail(new Error("Invalid IFC edition worker response"));return;}
   done=true;dispose();resolve(data.edition);
  };
  worker.onerror=event=>fail(ready?new Error(event.message||"IFC edition worker failed"):new IfcWorkerStartupError(event.message||"IFC edition worker failed to start"));
  worker.onmessageerror=()=>fail(new Error("IFC edition worker could not transfer the source"));
  try{control.signal?.throwIfAborted();worker.postMessage({kind:"detect-ready"} satisfies EditionRequest);}catch(failure){fail(failure);}
 });
}
