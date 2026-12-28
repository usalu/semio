import { readPart21Header, writePart21, type Part21Value } from "../../../../../../../📇️registry/🧬️contract/📐️part21/🟦️.ts";
import type { IfcExchangeDiagnostic, IfcTriangleMesh } from "../🚪️io/geometry.ts";
import type { IfcIoControl } from "../🚪️io/control.ts";
import type { SpatialIndex } from "./spatial-index.ts";

declare const IFC_WORKER_VERSION: string;

export type EarlierIfcEdition = "IFC4" | "IFC2X3";
export type IfcEdition = EarlierIfcEdition | "IFC4X3_ADD2";
export type EditionEntity = { id: bigint; typeName: string; name: string | undefined; editable: boolean; optional: boolean };
export type EditionPreview = { entities: EditionEntity[]; meshes: IfcTriangleMesh[]; findings: IfcExchangeDiagnostic[]; limited: boolean; fileName?: string };
export type EditionEdit = { kind: "set"; id: bigint; value: string | null } | { kind: "setFileName"; value: string } | { kind: "undo" } | { kind: "redo" };
export type EditionEditState = { revision: string; canUndo: boolean; canRedo: boolean };
export type EditionChange = { id: bigint; value: string | null } | { kind: "header"; field: "fileName"; value: string };
export type EditionRequest =
  | { kind: "open"; edition: EarlierIfcEdition; source: string | Blob; original: Blob; preview: boolean; replay: EditionEdit[] }
  | { kind: "edit"; revision: string; edit: EditionEdit }
  | { kind: "export"; revision: string }
  | { kind: "spatial"; revision: string };
export type EditionMessage =
  | { kind: "progress"; phase: string; completed: number; total: number }
  | { kind: "opened"; preview?: EditionPreview; state: EditionEditState }
  | { kind: "edited"; change: EditionChange; state: EditionEditState }
  | { kind: "exported"; file: Blob }
  | { kind: "spatial"; index: SpatialIndex }
  | { kind: "error"; message: string };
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
export function detectIfcEdition(source: string): IfcEdition {
  const { fileSchema } = readPart21Header(source, { maxInputLength: Math.max(source.length, 1), maxWork: 1_000_000 });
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

  async open(source: string, control: IfcIoControl): Promise<EditionPreview> {
    const response = await this.#connect(source, true, control);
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
    if (!this.#worker) await this.#connect(this.#original, false, control);
  }

  async #connect(source: string | Blob, preview: boolean, control: IfcIoControl): Promise<Extract<EditionResponse, { kind: "opened" }>> {
    this.close();
    const url = new URL("./edition-worker.js", import.meta.url);
    if (typeof IFC_WORKER_VERSION === "string") url.searchParams.set("v", IFC_WORKER_VERSION);
    this.#worker = new Worker(url, { type: "module" });
    try {
      const response = await this.#request({ kind: "open", edition: this.#edition, source, original: this.#original, preview, replay: this.#edits }, control);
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
        if (data.kind === "error") reject(new Error(data.message));
        else resolve(data);
      };
      worker.onerror = event => fail(new Error(event.message || "IFC preview worker failed"));
      worker.onmessageerror = () => fail(new Error("IFC preview worker could not transfer the model"));
      try { worker.postMessage(request); }
      catch (failure) { fail(failure); }
    });
  }
}
