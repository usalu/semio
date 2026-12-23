/** 📨️ CAD editor artifact: the model document, the interaction messages and responses, the document history, the interaction snapshot and the runtime options. */
import { SolidRef, type SpatialObjectRecord } from "@semio-tech/s-spatial-kernel-ts/geometry";
import type { LocalizedLabel } from "@semio-tech/s-spatial-kernel-ts/geometry/localized-label";
import { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import type { ModelSpace } from "@semio-tech/s-spatial-kernel-ts/geometry/model-space";
import { EMPTY_MODEL_DIFF, ModelDiff, SpatialKernel, SpatialPreviewKernel, applyModelDiff, isEmptyModelDiff } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { DisplayModel } from "../../🎬️actions/🖼️display-model/🟦️.ts";
import { ActionRegistry } from "../../🎬️actions/🧬️action-contract/🟦️.ts";
import { ConstructRunner } from "../../🎬️actions/🏃️action-execution/🟦️.ts";
import { InteractionSpatialResolved, StateEngineProvider } from "../../🎬️actions/🎰️interaction-state/🟦️.ts";
import type { InteractionRegistry } from "../📚️interaction-catalog/🟦️.ts";

// #region 📦️📄️document
// #region 📄️Document
/** 📄️ Single committed modeling operation node. */
export interface ShapeNode {
  readonly id: string;
  readonly operationKind: string;
  readonly solidRef?: SolidRef;
}

/** 📄️ Working document: model + committed shape nodes + command stack. */
export interface ModelDocument {
  readonly model: Model;
  nodes: ShapeNode[];
}

// #endregion 📄️Document
// #region 📨️Response
/** 📨️ Portable command outcome envelope (`diff` + `data` + messages). */
export interface InteractionMessage {
  readonly code: string;
  readonly message: LocalizedLabel;
  readonly path?: string;
}

/** 📨️ Result returned by `InteractionRuntime.commit` — modeling output is always `diff` (model geometry); `data` is auxiliary. */
export interface InteractionResponse<TData = unknown> {
  readonly ok: boolean;
  readonly errors: readonly InteractionMessage[];
  readonly warnings: readonly InteractionMessage[];
  readonly infos: readonly InteractionMessage[];
  readonly diff: ModelDiff;
  readonly data: TData | null;
  /** 📦️ Context clone immediately before the post-commit `confirm` transition; null when commit aborted before confirm. */
  readonly archiveContext: Record<string, unknown> | null;
}

/** 📨️ Default empty success payload for guards and early returns. */
export const EMPTY_INTERACTION_RESPONSE: InteractionResponse<null> = {
  ok: true,
  errors: [],
  warnings: [],
  infos: [],
  diff: EMPTY_MODEL_DIFF,
  data: null,
  archiveContext: null,
};

/** 🧱️ One object row a commit created, changed or removed. */
export interface ObjectChange {
  readonly id: string;
  readonly before: SpatialObjectRecord | null;
  readonly after: SpatialObjectRecord | null;
}

/** 🧱️ Writes one side of the object changes into `model`. */
export function applyObjectChanges(model: Model, changes: readonly ObjectChange[], side: "before" | "after"): void {
  if (changes.length === 0) return;
  for (const change of changes) {
    const row = change[side];
    if (row) model.objects[change.id] = row;
    else delete model.objects[change.id];
  }
  model.bump();
}

/** 📄️ One committed model change plus inverse diff for document-level undo/redo. */
export interface Modification {
  readonly id: string;
  readonly interactionId: string;
  readonly label: LocalizedLabel;
  readonly result: InteractionResponse;
  readonly backwardsDiff: ModelDiff;
  readonly objects?: readonly ObjectChange[];
}

/** 📄️ Two-stack modification history (undo / redo) keyed by model diffs. */
export class DocumentHistory {
  private undoStack: Modification[] = [];
  private redoStack: Modification[] = [];

  record(mod: Modification): void {
    if (isEmptyModelDiff(mod.result.diff)) return;
    this.undoStack.push(mod);
    this.redoStack = [];
  }

  peekUndo(): Modification | null {
    const n = this.undoStack.length;
    return n ? this.undoStack[n - 1]! : null;
  }

  peekRedo(): Modification | null {
    const n = this.redoStack.length;
    return n ? this.redoStack[n - 1]! : null;
  }

  /** 📚️ Committed undo stack in document order for renderer views. */
  entries(): readonly Modification[] {
    return [...this.undoStack];
  }

  /** 🧹️ Drops undo and redo stacks when the host swaps the base document. */
  clear(): void {
    this.undoStack = [];
    this.redoStack = [];
  }

  undo(doc: ModelDocument): Modification | null {
    const mod = this.undoStack.pop();
    if (!mod) return null;
    applyModelDiff(doc.model, mod.backwardsDiff);
    applyObjectChanges(doc.model, mod.objects ?? [], "before");
    this.redoStack.push(mod);
    return mod;
  }

  redo(doc: ModelDocument): Modification | null {
    const mod = this.redoStack.pop();
    if (!mod) return null;
    applyModelDiff(doc.model, mod.result.diff);
    applyObjectChanges(doc.model, mod.objects ?? [], "after");
    this.undoStack.push(mod);
    return mod;
  }
}

// #endregion 📨️Response
// #region 📜️Interaction
/** 🩺️ Non-fatal runtime diagnostic surfaced in snapshots. */
export interface Diagnostic {
  readonly severity: "info" | "warning" | "error";
  readonly code: string;
  readonly message: LocalizedLabel;
}

/** 📜️ Host frame while a nested interaction session is active (chain via `outer`). */
export interface InteractionNestedHostFrame {
  readonly hostInteractionId: string;
  readonly hostState: string;
  readonly hostContext: Record<string, unknown>;
  readonly outer?: InteractionNestedHostFrame;
}

/** 📜️ Serializable interaction snapshot for hosts and renderers. */
export interface InteractionSnapshot {
  readonly interactionId: string;
  readonly state: string;
  readonly revision: number;
  readonly context: Record<string, unknown>;
  readonly display: DisplayModel;
  readonly spatialInteraction: InteractionSpatialResolved;
  readonly capabilities: { readonly canCommit: boolean; readonly canCancel: boolean; readonly canUndo: boolean; readonly canRedo: boolean };
  readonly diagnostics: readonly Diagnostic[];
  readonly lastResponse: InteractionResponse | null;
  readonly nested?: InteractionNestedHostFrame;
}

export type SpatialComputeMode = "fast" | "precise";

export interface InteractionRuntimeOptions {
  readonly kernel: SpatialKernel;
  readonly previewKernel?: SpatialPreviewKernel;
  readonly mode?: SpatialComputeMode;
  readonly document: ModelDocument;
  readonly history?: DocumentHistory;
  readonly stateEngine?: StateEngineProvider;
  readonly actions?: ActionRegistry;
  readonly interactions?: InteractionRegistry;
  readonly query?: ConstructRunner;
  readonly activeModelDefinitionId?: string | null;
  /** 🔗️ The model space `document.model` is the `modelId` model of: a vertex-move commit is carried into the models linked by primitive hash and unlinked models are reported as warnings. */
  readonly linkedSpace?: { readonly space: ModelSpace; readonly modelId: string };
}
// #endregion 📜️Interaction
// #endregion 📦️📄️document
