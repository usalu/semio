import { decodeIfc4 } from "../../../../4️⃣4/🪆️subsets/✳️any/🚪️io/🟦️.ts";
import { Ifc4NameOwner } from "../../../../4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts";
import { ifc4AttributeDeclarations, ifc4IsSubtype } from "../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📚️catalog/🟦️.ts";
import { projectControlled as projectIfc4, type GeometryScene } from "../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/🟦️.ts";
import { decodeIfc2x3 } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🚪️io/🟦️.ts";
import { Ifc2x3NameOwner } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts";
import { ifc2x3AttributeDeclarations, ifc2x3IsSubtype } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📚️catalog/🟦️.ts";
import { projectControlled as projectIfc2x3 } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📐️geometry/🟦️.ts";
import { projectEarlierIfcSpatial } from "./edition-spatial.ts";
import { exportEarlierIfcSource } from "./edition-source.ts";
import type { IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import type { SpatialIndex } from "./spatial-index.ts";
import type { EditionChange, EditionEdit, EditionEditState, EditionEntity, EditionMessage, EditionPreview, EditionRequest } from "./edition.ts";

const worker = globalThis as unknown as {
  onmessage: (event: MessageEvent<EditionRequest>) => void;
  postMessage: (message: EditionMessage) => void;
};

type Editor = {
  owner: {
    readonly revision: string;
    readonly canUndo: boolean;
    readonly canRedo: boolean;
    setName(revision: string, id: bigint, value: string | null): EditionChange;
    setFileName(revision: string, value: string): EditionChange;
    undo(revision: string): EditionChange;
    redo(revision: string): EditionChange;
  };
  export: () => Promise<Blob>;
  record: (change: EditionChange) => void;
  spatial: () => SpatialIndex;
};

let editor: Editor | undefined;
let busy = false;
let latest = -Infinity;

function progress(phase: string, completed: number, total: number): void {
  const now = performance.now();
  if (now - latest >= 75) {
    latest = now;
    worker.postMessage({ kind: "progress", phase, completed, total });
  }
}

function state(owner: Editor["owner"]): EditionEditState {
  return { revision: owner.revision, canUndo: owner.canUndo, canRedo: owner.canRedo };
}

function change(owner: Editor["owner"], revision: string, edit: EditionEdit): EditionChange {
  if (edit.kind === "set") return owner.setName(revision, edit.id, edit.value);
  if (edit.kind === "setFileName") return owner.setFileName(revision, edit.value);
  return edit.kind === "undo" ? owner.undo(revision) : owner.redo(revision);
}

function preview(entities: EditionEntity[], scene: GeometryScene, fileName?: string): EditionPreview {
  const meshes = scene.meshes.map(mesh => ({
    entityId: mesh.representation, productId: mesh.product, name: mesh.label,
    positions: mesh.vertices, indices: mesh.triangles.flat(),
  }));
  const findings = scene.issues.map(issue => ({ code: "geometry.preview", severity: "warning" as const, message: issue.reason, entityIds: [issue.entity] }));
  return { entities, meshes, findings, limited: scene.status !== "complete", fileName };
}

function sourceSlots(count: number, rowAt: (index: number) => { id: bigint; typeName: string } | undefined,
  attributes: (typeName: string) => readonly { name: string; derived: boolean }[] | undefined,
  changes: ReadonlyMap<bigint, string | null>): Map<bigint, Map<number, IfcValue>> {
  const slots = new Map<bigint, Map<number, IfcValue>>();
  if (!changes.size) return slots;
  for (let index = 0; index < count; index++) {
    if (index % 1024 === 0) progress("edition-source-plan", index, count);
    const row = rowAt(index); if (!row || !changes.has(row.id)) continue;
    if (slots.has(row.id)) throw new Error("edition.source-identity");
    const names = (attributes(row.typeName) ?? []).map((field, index) => ({ field, index })).filter(row => row.field.name.toUpperCase() === "NAME" && !row.field.derived);
    if (names.length !== 1) throw new Error("edition.source-name");
    const value = changes.get(row.id)!;
    slots.set(row.id, new Map([[names[0]!.index, value === null ? { kind: "unset" } : { kind: "string", value }]]));
  }
  if (slots.size !== changes.size) throw new Error("edition.source-identity");
  return slots;
}

async function open(request: Extract<EditionRequest, { kind: "open" }>): Promise<void> {
  if (request.replay.length > 16_384) throw new Error("IFC edit history limit reached");
  const source = typeof request.source === "string" ? request.source : await request.source.text();
  if (await request.original.text() !== source) throw new Error("edition.source-mismatch");
  const nameChanges = new Map<bigint, string | null>();
  let fileNameChange: string | undefined;
  const record = (applied: EditionChange) => {
    if ("kind" in applied) fileNameChange = applied.value;
    else nameChanges.set(applied.id, applied.value);
  };
  const outputControl = { progress: ({ phase, completed, total }: { phase: string; completed: number; total: number }) => progress(phase, completed, total) };
  const entities: EditionEntity[] = [];
  const options = { progress: (work: number, budget: number) => { progress("edition-parse", work, budget); return true; } };
  const projectProgress = ({ work, budget }: { work: number; budget: number }) => {
    progress("prototype-preview", work, budget);
    return "continue" as const;
  };
  let scene: GeometryScene | undefined;
  let opened: Editor;
  let fileName: string | undefined;
  if (request.edition === "IFC4") {
    const model = decodeIfc4(source, options);
    const headerName = model.header.fileName[0];
    if (headerName?.kind === "string") fileName = headerName.value;
    const owner = new Ifc4NameOwner(model);
    opened = { owner, record,
      export: () => exportEarlierIfcSource(request.original, source,
        sourceSlots(model.entities.length, index => { const entity = model.entities[index]!; return entity.complex?.length ? undefined : { id: entity.id, typeName: entity.name }; }, ifc4AttributeDeclarations, nameChanges),
        fileNameChange, outputControl),
      spatial: () => projectEarlierIfcSpatial("IFC4", model, progress) };
    if (request.preview) {
      for (const entity of model.entities) {
        if (!ifc4IsSubtype(entity.name, "IFCROOT")) continue;
        const attributes = ifc4AttributeDeclarations(entity.name) ?? [];
        const index = attributes.findIndex(attribute => attribute.name.toUpperCase() === "NAME" && !attribute.derived);
        const value = entity.args[index], optional = attributes[index]?.optional ?? false;
        if (index >= 0) entities.push({
          id: entity.id, typeName: entity.name, name: value?.kind === "string" ? value.value : undefined,
          editable: !entity.complex?.length && (value?.kind === "string" || (value?.kind === "unset" && optional)), optional,
        });
      }
      scene = projectIfc4(model, undefined, projectProgress);
    }
  } else {
    const model = decodeIfc2x3(source, options);
    const headerName = model.document.header.fileName[0];
    if (headerName?.kind === "str") fileName = headerName.value;
    const owner = new Ifc2x3NameOwner(model);
    opened = { owner, record,
      export: () => exportEarlierIfcSource(request.original, source,
        sourceSlots(model.document.instances.length, index => { const instance = model.document.instances[index]!; return instance.entities.length === 1 ? { id: instance.id, typeName: instance.entities[0]!.typeName } : undefined; }, ifc2x3AttributeDeclarations, nameChanges),
        fileNameChange, outputControl),
      spatial: () => projectEarlierIfcSpatial("IFC2X3", model, progress) };
    if (request.preview) {
      for (const instance of model.document.instances) {
        if (instance.entities.length !== 1) continue;
        const entity = instance.entities[0]!;
        if (!ifc2x3IsSubtype(entity.typeName, "IFCROOT")) continue;
        const attributes = ifc2x3AttributeDeclarations(entity.typeName) ?? [];
        const index = attributes.findIndex(attribute => attribute.name.toUpperCase() === "NAME" && !attribute.derived);
        const value = entity.arguments[index], optional = attributes[index]?.optional ?? false;
        if (index >= 0) entities.push({
          id: instance.id, typeName: entity.typeName, name: value?.kind === "str" ? value.value : undefined,
          editable: value?.kind === "str" || (value?.kind === "unset" && optional), optional,
        });
      }
      scene = projectIfc2x3(model, undefined, projectProgress);
    }
  }
  const rows = new Map(entities.map(row => [row.id, row]));
  for (const [index, edit] of request.replay.entries()) {
    const applied = change(opened.owner, opened.owner.revision, edit);
    opened.record(applied);
    if ("kind" in applied) {
      fileName = applied.value;
    } else {
      const row = rows.get(applied.id);
      if (row) row.name = applied.value ?? undefined;
    }
    progress("edition-replay", index + 1, request.replay.length);
  }
  editor = opened;
  worker.postMessage({ kind: "opened", preview: scene && preview(entities, scene, fileName), state: state(opened.owner) });
}

worker.onmessage = async ({ data }) => {
  if (busy) {
    worker.postMessage({ kind: "error", message: "An IFC worker request is already active" });
    return;
  }
  busy = true;
  try {
    latest = -Infinity;
    if (data.kind === "open") return await open(data);
    if (!editor || data.revision !== editor.owner.revision) throw new Error("The IFC worker revision changed");
    if (data.kind === "edit") {
      const applied = change(editor.owner, data.revision, data.edit);
      editor.record(applied);
      worker.postMessage({ kind: "edited", change: applied, state: state(editor.owner) });
    } else if (data.kind === "spatial") {
      const index = editor.spatial();
      worker.postMessage({ kind: "spatial", index });
    } else {
      const file = await editor.export();
      worker.postMessage({ kind: "exported", file });
    }
  }
  catch (failure) { worker.postMessage({ kind: "error", message: failure instanceof Error ? failure.message : String(failure) }); }
  finally { busy = false; }
};
