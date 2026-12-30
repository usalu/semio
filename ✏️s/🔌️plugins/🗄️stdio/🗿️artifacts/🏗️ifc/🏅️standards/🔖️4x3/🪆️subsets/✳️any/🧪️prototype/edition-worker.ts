import {IFC_LABEL_MAX_CODE_UNITS,validateLabelPayload,validatePrivateScalar,type PrivateScalarValue} from "../../../../../🔎️details/✏️edit/private_label.ts";
import { hostContinuations } from "@semio-tech/framework-async/continuation";
import { LengthUnitWork, DEFAULT_LENGTH_UNIT_LIMITS } from "../../../../../📐️geometry/📏️units/🟦️.ts";
import type { GeometryGraph } from "../../../../../📐️geometry/📖️graph/🟦️.ts";
import { Ifc4GeometryGraph } from "../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/📖️reader/🟦️.ts";
import { Ifc2x3GeometryGraph } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📐️geometry/📖️reader/🟦️.ts";
import { decodeIfc4 } from "../../../../4️⃣4/🪆️subsets/✳️any/🚪️io/🟦️.ts";
import { Ifc4NameOwner, ifc4SupportsLongName } from "../../../../4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts";
import { ifc4AttributeDeclarations, ifc4IsSubtype } from "../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📚️catalog/🟦️.ts";
import { projectControlled as projectIfc4, type GeometryScene } from "../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/🟦️.ts";
import { decodeIfc2x3 } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🚪️io/🟦️.ts";
import { Ifc2x3NameOwner, ifc2x3SupportsLongName } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts";
import { ifc2x3AttributeDeclarations, ifc2x3IsSubtype } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📚️catalog/🟦️.ts";
import { projectControlled as projectIfc2x3 } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📐️geometry/🟦️.ts";
import { projectEarlierIfcSpatial } from "./edition-spatial.ts";
import { exportEarlierIfcSource } from "./edition-source.ts";
import { writeIfcStepValue } from "../🚪️io/step-values.ts";
import type { IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import type { SpatialIndex } from "./spatial-index.ts";
import { detectIfcEdition, probeIfcEdition, ifcEditionFailureReason } from "./edition.ts";
import { IfcUtf8Error, readIfcUtf8 } from "../🚪️io/control.ts";
import type { EditionChange, EditionEdit, EditionEditState, EditionEntity, EditionMessage, EditionPreview, EditionRequest } from "./edition.ts";

async function resolveEarlierMeasurement<V>(graph: GeometryGraph<V>, progress: (work: number) => void = () => {}, signal?: AbortSignal): Promise<number | undefined> {
 if (!Number.isSafeInteger(graph.length) || graph.length < 1 || graph.length > DEFAULT_LENGTH_UNIT_LIMITS.entities) return undefined;
 signal?.throwIfAborted();
 const source = graph.sourceIdentity(), length = graph.length, index = new Map<bigint, number>();
 const declaredRoots = new Set<bigint>();
 const slice = 256;
 let work = 0, project: bigint | undefined, unit: LengthUnitWork | undefined;
 const checkpoint = () => {
  signal?.throwIfAborted();
  if (++work % slice === 0) {
   progress(work);
   return hostContinuations.yieldContinuation();
  }
 };
 try {
  for (let i = 0; i < length; i++) {
   const entity = graph.entity(i);
   if (!entity || entity.id <= 0n || index.has(entity.id)) return undefined;
   index.set(entity.id, i);
   if (entity.name === "IFCPROJECT") { if (project !== undefined || entity.constituentCount !== 1) return undefined; project = entity.id; }
   if (entity.name === "IFCMAPPEDITEM" || entity.name === "IFCREPRESENTATIONMAP") return undefined;
   { const pending = checkpoint(); if (pending) await pending; }
  }
  if (project === undefined || graph.sourceIdentity() !== source || graph.length !== length) return undefined;
  const root = graph.entity(index.get(project)!), contexts = graph.values.aggregate(root?.args[7]);
  if (!contexts?.length || contexts.length > length) return undefined;
  for (const value of contexts) {
   const id = graph.values.reference(value);
   if (id === undefined || declaredRoots.has(id)) return undefined;
   const ordinal = index.get(id), context = ordinal === undefined ? undefined : graph.entity(ordinal);
   if (!context || context.name !== "IFCGEOMETRICREPRESENTATIONCONTEXT" || context.constituentCount !== 1) return undefined;
   declaredRoots.add(id);
   const pending = checkpoint();
   if (pending) await pending;
  }
  let shapeRoot: bigint | undefined;
  for (let i = 0; i < length; i++) {
   const entity = graph.entity(i);
   if (!entity) return undefined;
   if (entity.name === "IFCSHAPEREPRESENTATION" || entity.name === "IFCSHAPEMODEL") {
    if (entity.constituentCount !== 1) return undefined;
    let id = graph.values.reference(entity.args[0]);
    const seen = new Set<bigint>();
    while (id !== undefined && !declaredRoots.has(id)) {
     if (seen.has(id) || seen.size >= DEFAULT_LENGTH_UNIT_LIMITS.depth) return undefined;
     seen.add(id);
     const ordinal = index.get(id), context = ordinal === undefined ? undefined : graph.entity(ordinal);
     if (!context || context.constituentCount !== 1 || context.name !== "IFCGEOMETRICREPRESENTATIONSUBCONTEXT") return undefined;
     id = graph.values.reference(context.args[6]);
     { const pending = checkpoint(); if (pending) await pending; }
    }
    if (id === undefined || (shapeRoot !== undefined && shapeRoot !== id)) return undefined;
    shapeRoot = id;
   }
   { const pending = checkpoint(); if (pending) await pending; }
  }
  if (shapeRoot === undefined || graph.sourceIdentity() !== source || graph.length !== length) return undefined;
  unit = new LengthUnitWork(project, 0n);
  for (;;) {
   signal?.throwIfAborted();
   const result = unit.advance(graph, 0n, slice);
   if (result.status === "resolved") return result.metresPerUnit;
   if (result.status !== "pending") return undefined;
   progress(work += slice);
   await hostContinuations.yieldContinuation();
  }
 } finally {
  if (unit) while (!unit.close(slice)) await hostContinuations.yieldContinuation();
  let retired = 0;
  for (const lookup of [index, declaredRoots]) {
   for (const id of lookup.keys()) {
    lookup.delete(id);
    if (++retired % slice === 0) await hostContinuations.yieldContinuation();
   }
  }
 }
}

const worker = globalThis as unknown as {
  onmessage: (event: MessageEvent<EditionRequest>) => void;
  postMessage: (message: EditionMessage) => void;
};

type PropertyWorkControl={signal:AbortSignal;yieldControl:()=>Promise<void>;progress:(phase:string,completed:number,total:number)=>void};
type Editor = {
  owner: {
    readonly revision: string;
    readonly canUndo: boolean;
    readonly canRedo: boolean;
    readProperties(revision:string,product:bigint,requestId:string,progress:(work:number,limit:number)=>void):Promise<Extract<EditionMessage,{kind:"properties"}>>;
    setPrivateScalar(revision:string,request:Extract<EditionEdit,{kind:"setPrivateScalar"}>,control:PropertyWorkControl):Promise<EditionChange>;
    checkPrivateScalar(revision:string,request:{product:bigint;set:bigint;relation:bigint;property:bigint},requestId:string,expected:"IFCBOOLEAN"|"IFCINTEGER"|"IFCTEXT",progress:(phase:string,work:number,limit:number)=>void):Promise<Extract<EditionMessage,{kind:"property-scalar-eligibility"}>>;
    setPrivateLabel(revision: string, request: Extract<EditionEdit, {kind:"setPrivateLabel"}>, control: PropertyWorkControl): Promise<EditionChange>;
    checkPrivateLabel(revision:string,request:{product:bigint;set:bigint;relation:bigint;property:bigint},requestId:string,progress:(phase:string,work:number,limit:number)=>void):Promise<Extract<EditionMessage,{kind:"property-eligibility"}>>;
    setName(revision: string, id: bigint, value: string | null): EditionChange;
    setDescription(revision: string, id: bigint, value: string | null): EditionChange;
    setObjectType(revision: string, id: bigint, value: string | null): EditionChange;
    setTag(revision: string, id: bigint, value: string | null): EditionChange;
    setLongName(revision: string, id: bigint, value: string | null): EditionChange;
    setFileName(revision: string, value: string): EditionChange;
    undo(revision: string): EditionChange;
    undoControlled(revision: string, control: PropertyWorkControl): Promise<EditionChange>;
    redoControlled(revision: string, control: PropertyWorkControl): Promise<EditionChange>;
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

async function change(owner: Editor["owner"], revision: string, edit: EditionEdit): Promise<EditionChange> {
  const control:PropertyWorkControl={signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress};
  if(edit.kind==="setPrivateScalar"){if(Object.keys(edit).length!==6||![edit.product,edit.set,edit.relation,edit.property].every(id=>typeof id==="bigint"&&id>0n))throw Error("ifc.scalar.input");const value=validatePrivateScalar(edit.value);if(value.kind==="text"){const encoded=writeIfcStepValue({kind:"string",value:value.value});if(new TextEncoder().encode(encoded.slice(1,-1)).byteLength>32767)throw Error("ifc.text.exchange-length");}return await owner.setPrivateScalar(revision,{...edit,value},control);}
  if(edit.kind==="setPrivateLabel"){if(Object.keys(edit).length!==6||![edit.product,edit.set,edit.relation,edit.property].every(id=>typeof id==="bigint"&&id>0n)||typeof edit.value!=="string")throw Error("ifc.label.input");if(edit.value.length>IFC_LABEL_MAX_CODE_UNITS)throw Error("ifc.label.length");validateLabelPayload({value:edit.value});const encoded=writeIfcStepValue({kind:"string",value:edit.value});if(new TextEncoder().encode(encoded.slice(1,-1)).byteLength>32767)throw Error("ifc.label.exchange-length");return await owner.setPrivateLabel(revision,edit,control);}
  if (edit.kind === "set" || edit.kind === "setDescription" || edit.kind === "setObjectType" || edit.kind === "setTag" || edit.kind === "setLongName") {
    const objectType = edit.kind === "setObjectType", tag = edit.kind === "setTag", name = edit.kind === "set", longName = edit.kind === "setLongName";
    if (objectType && edit.value === null) throw new Error("ifc.object-type.clear-unsupported");
    if (edit.value !== null) {
      if (typeof edit.value !== "string" || edit.value.length > 32767) throw new Error(longName ? "ifc.long-name.exchange-length" : name ? "ifc.name.exchange-length" : tag ? "ifc.tag.exchange-length" : objectType ? "ifc.object-type.exchange-length" : "ifc.description.exchange-length");
      let encoded: string;
      try { encoded = writeIfcStepValue({kind:"string",value:edit.value}); } catch (failure) { if (longName) throw new Error("ifc.long-name.invalid"); if (name) throw new Error("ifc.name.invalid"); if (tag) throw new Error("ifc.tag.invalid"); if (objectType) throw new Error("ifc.object-type.invalid"); throw failure; }
      if (new TextEncoder().encode(encoded.slice(1, -1)).byteLength > 32767) throw new Error(longName ? "ifc.long-name.exchange-length" : name ? "ifc.name.exchange-length" : tag ? "ifc.tag.exchange-length" : objectType ? "ifc.object-type.exchange-length" : "ifc.description.exchange-length");
    }
    return longName ? owner.setLongName(revision, edit.id, edit.value) : name ? owner.setName(revision, edit.id, edit.value) : tag ? owner.setTag(revision, edit.id, edit.value) : objectType ? owner.setObjectType(revision, edit.id, edit.value) : owner.setDescription(revision, edit.id, edit.value);
  }
  if (edit.kind === "setFileName") return owner.setFileName(revision, edit.value);
  return edit.kind === "undo" ? await owner.undoControlled(revision,control) : await owner.redoControlled(revision,control);
}

function preview(entities: EditionEntity[], scene: GeometryScene, fileName?: string, metresPerUnit?: number): EditionPreview {
  const meshes = scene.meshes.map(mesh => ({
    entityId: mesh.representation, productId: mesh.product, name: mesh.label,
    positions: mesh.vertices, indices: mesh.triangles.flat(),
  }));
  const findings = scene.issues.map(issue => ({ code: "geometry.preview", severity: "warning" as const, message: issue.reason, entityIds: [issue.entity] }));
  return { entities, meshes, findings, limited: scene.status !== "complete", fileName, metresPerUnit };
}

function sourceSlots(count: number, rowAt: (index: number) => { id: bigint; typeName: string } | undefined,
  attributes: (typeName: string) => readonly { name: string; derived: boolean }[] | undefined,
  names: ReadonlyMap<bigint, string | null>, descriptions: ReadonlyMap<bigint, string | null>, objects: ReadonlyMap<bigint, string | null>, tags: ReadonlyMap<bigint, string | null>, longNames: ReadonlyMap<bigint, string | null>): Map<bigint, Map<number, IfcValue>> {
  const slots = new Map<bigint, Map<number, IfcValue>>(), seen = new Set<bigint>();
  if (!names.size && !descriptions.size && !objects.size && !tags.size && !longNames.size) return slots;
  for (let index = 0; index < count; index++) {
    if (index % 1024 === 0) progress("edition-source-plan", index, count);
    const row = rowAt(index); if (!row || (!names.has(row.id) && !descriptions.has(row.id) && !objects.has(row.id) && !tags.has(row.id) && !longNames.has(row.id))) continue;
    if (seen.has(row.id)) throw new Error("edition.source-identity");
    seen.add(row.id);
    const fields = attributes(row.typeName) ?? [], values = new Map<number, IfcValue>();
    for (const [field, changes] of [["NAME", names], ["DESCRIPTION", descriptions], ["OBJECTTYPE", objects], ["TAG", tags], ["LONGNAME", longNames]] as const) {
      if (!changes.has(row.id)) continue;
      const found = fields.map((item, index) => ({ item, index })).filter(item => item.item.name.toUpperCase() === field && !item.item.derived);
      if (found.length !== 1) throw new Error("edition.source-field");
      const value = changes.get(row.id)!;
      values.set(found[0]!.index, value === null ? { kind: "unset" } : { kind: "string", value });
    }
    slots.set(row.id, values);
  }
  for (const id of names.keys()) if (!seen.has(id)) throw new Error("edition.source-identity");
  for (const id of descriptions.keys()) if (!seen.has(id)) throw new Error("edition.source-identity");
  for (const id of objects.keys()) if (!seen.has(id)) throw new Error("edition.source-identity");
  for (const id of tags.keys()) if (!seen.has(id)) throw new Error("edition.source-identity");
  for (const id of longNames.keys()) if (!seen.has(id)) throw new Error("edition.source-identity");
  return slots;
}

async function open(request: Extract<EditionRequest, { kind: "open" }>): Promise<void> {
  if (request.replay.length > 16_384) throw new Error("IFC edit history limit reached");
  const original = request.source;
  const source = await readIfcUtf8(original.stream(), original.size, { progress: event => progress(event.phase, event.completed, event.total) });
  const nameChanges = new Map<bigint, string | null>();
  const descriptionChanges = new Map<bigint, string | null>();
  const objectChanges = new Map<bigint, string | null>();
  const tagChanges = new Map<bigint, string | null>();
  const longNameChanges = new Map<bigint, string | null>();
  const labelChanges = new Map<bigint, {slot:number;value:string}>();
  const scalarChanges = new Map<bigint,{slot:number;value:PrivateScalarValue}>();
  let fileNameChange: string | undefined;
  const record = (applied: EditionChange) => {
    if ("kind" in applied && applied.kind === "property-scalar") scalarChanges.set(applied.id,{slot:applied.slot,value:applied.value});
    else if ("kind" in applied && applied.kind === "property") labelChanges.set(applied.id,{slot:applied.slot,value:applied.value});
    else if ("kind" in applied) fileNameChange = applied.value;
    else (applied.field === "longName" ? longNameChanges : applied.field === "tag" ? tagChanges : applied.field === "objectType" ? objectChanges : applied.field === "description" ? descriptionChanges : nameChanges).set(applied.id, applied.value);
  };
  const outputControl = { progress: ({ phase, completed, total }: { phase: string; completed: number; total: number }) => progress(phase, completed, total) };
  const entities: EditionEntity[] = [];
  const options = { progress: (work: number, budget: number) => { progress("edition-parse", work, budget); return true; } };
  const projectProgress = ({ work, budget }: { work: number; budget: number }) => {
    progress("prototype-preview", work, budget);
    return "continue" as const;
  };
  let scene: GeometryScene | undefined;
  let metresPerUnit: number | undefined;
  let opened: Editor;
  let fileName: string | undefined;
  if (request.edition === "IFC4") {
    const model = decodeIfc4(source, options);
    const headerName = model.header.fileName[0];
    if (headerName?.kind === "string") fileName = headerName.value;
    const owner = new Ifc4NameOwner(model);
    opened = { owner, record,
      export: () => exportEarlierIfcSource(original, source,
        sourceSlots(model.entities.length, index => { const entity = model.entities[index]!; return entity.complex?.length ? undefined : { id: entity.id, typeName: entity.name }; }, ifc4AttributeDeclarations, nameChanges, descriptionChanges, objectChanges, tagChanges, longNameChanges),
        fileNameChange, outputControl, labelChanges, scalarChanges),
      spatial: () => projectEarlierIfcSpatial("IFC4", model, progress) };
    if (request.preview) {
      for (const entity of model.entities) {
        if (!ifc4IsSubtype(entity.name, "IFCROOT")) continue;
        const attributes = ifc4AttributeDeclarations(entity.name) ?? [];
        const guidIndex = attributes.findIndex(attribute => attribute.name.toUpperCase() === "GLOBALID" && !attribute.derived);
        const guid = entity.args[guidIndex];
        const globalId = !entity.complex?.length && guid?.kind === "string" && /^[0-3][0-9A-Za-z_$]{21}$/u.test(guid.value) ? guid.value : undefined;
        const index = attributes.findIndex(attribute => attribute.name.toUpperCase() === "NAME" && !attribute.derived);
        const value = entity.args[index], optional = attributes[index]?.optional ?? false;
        const ds = attributes.map((item, slot) => ({ item, slot })).filter(row => row.item.name === "Description" && !row.item.derived);
        const desc = ds.length === 1 ? ds[0] : undefined, dv = desc && entity.args[desc.slot];
        const os = attributes.map((item, slot) => ({ item, slot })).filter(row => row.item.name === "ObjectType" && !row.item.derived && row.item.typeExpr.kind === "named" && row.item.typeExpr.name === "IFCLABEL");
        const obj = os.length === 1 ? os[0] : undefined, ov = obj && entity.args[obj.slot];
        const ts = attributes.map((item, slot) => ({ item, slot })).filter(row => row.item.name === "Tag" && !row.item.derived && row.item.optional && row.item.typeExpr.kind === "named" && row.item.typeExpr.name === "IFCIDENTIFIER");
        const tag = ts.length === 1 ? ts[0] : undefined, tv = tag && entity.args[tag.slot];
        const ls = attributes.map((item, slot) => ({ item, slot })).filter(row => row.item.name === "LongName" && !row.item.derived && row.item.optional && row.item.typeExpr.kind === "named" && row.item.typeExpr.name === "IFCLABEL");
        const ln = ls.length === 1 ? ls[0] : undefined, lv = ln && entity.args[ln.slot];
        if (index >= 0) entities.push({
          id: entity.id, globalId, typeName: entity.name, name: value?.kind === "string" ? value.value : undefined,
          editable: !entity.complex?.length && (value?.kind === "string" || (value?.kind === "unset" && optional)), optional,
          description: dv?.kind === "string" ? dv.value : undefined, descriptionOptional: desc?.item.optional ?? false,
          descriptionEditable: !entity.complex?.length && !!desc && (dv?.kind === "string" || (dv?.kind === "unset" && desc.item.optional)),
          objectType: ov?.kind === "string" ? ov.value : undefined, objectTypeEditable: !entity.complex?.length && !!obj && (ov?.kind === "string" || (ov?.kind === "unset" && obj.item.optional)),
          tag: tv?.kind === "string" ? tv.value : undefined, tagEditable: !entity.complex?.length && ifc4IsSubtype(entity.name, "IFCELEMENT") && !!tag && (tv?.kind === "string" || tv?.kind === "unset"),
          longName: lv?.kind === "string" ? lv.value : undefined, longNameEditable: !entity.complex?.length && ifc4SupportsLongName(entity.name) && !!ln && (lv?.kind === "string" || lv?.kind === "unset"),
        });
      }
      scene = projectIfc4(model, undefined, projectProgress);
      const graph = new Ifc4GeometryGraph(model);
      metresPerUnit = await resolveEarlierMeasurement(graph, work => progress("edition-units", work, graph.length * 68 + 256));
    }
  } else {
    const model = decodeIfc2x3(source, options);
    const headerName = model.document.header.fileName[0];
    if (headerName?.kind === "str") fileName = headerName.value;
    const owner = new Ifc2x3NameOwner(model);
    opened = { owner, record,
      export: () => exportEarlierIfcSource(original, source,
        sourceSlots(model.document.instances.length, index => { const instance = model.document.instances[index]!; return instance.entities.length === 1 ? { id: instance.id, typeName: instance.entities[0]!.typeName } : undefined; }, ifc2x3AttributeDeclarations, nameChanges, descriptionChanges, objectChanges, tagChanges, longNameChanges),
        fileNameChange, outputControl, labelChanges, scalarChanges),
      spatial: () => projectEarlierIfcSpatial("IFC2X3", model, progress) };
    if (request.preview) {
      for (const instance of model.document.instances) {
        if (instance.entities.length !== 1) continue;
        const entity = instance.entities[0]!;
        if (!ifc2x3IsSubtype(entity.typeName, "IFCROOT")) continue;
        const attributes = ifc2x3AttributeDeclarations(entity.typeName) ?? [];
        const guidIndex = attributes.findIndex(attribute => attribute.name.toUpperCase() === "GLOBALID" && !attribute.derived);
        const guid = entity.arguments[guidIndex];
        const globalId = guid?.kind === "str" && /^[0-3][0-9A-Za-z_$]{21}$/u.test(guid.value) ? guid.value : undefined;
        const index = attributes.findIndex(attribute => attribute.name.toUpperCase() === "NAME" && !attribute.derived);
        const value = entity.arguments[index], optional = attributes[index]?.optional ?? false;
        const ds = attributes.map((item, slot) => ({ item, slot })).filter(row => row.item.name === "Description" && !row.item.derived);
        const desc = ds.length === 1 ? ds[0] : undefined, dv = desc && entity.arguments[desc.slot];
        const os = attributes.map((item, slot) => ({ item, slot })).filter(row => row.item.name === "ObjectType" && !row.item.derived && row.item.typeExpr.kind === "named" && row.item.typeExpr.name === "IFCLABEL");
        const obj = os.length === 1 ? os[0] : undefined, ov = obj && entity.arguments[obj.slot];
        const ts = attributes.map((item, slot) => ({ item, slot })).filter(row => row.item.name === "Tag" && !row.item.derived && row.item.optional && row.item.typeExpr.kind === "named" && row.item.typeExpr.name === "IFCIDENTIFIER");
        const tag = ts.length === 1 ? ts[0] : undefined, tv = tag && entity.arguments[tag.slot];
        const ls = attributes.map((item, slot) => ({ item, slot })).filter(row => row.item.name === "LongName" && !row.item.derived && row.item.optional && row.item.typeExpr.kind === "named" && row.item.typeExpr.name === "IFCLABEL");
        const ln = ls.length === 1 ? ls[0] : undefined, lv = ln && entity.arguments[ln.slot];
        if (index >= 0) entities.push({
          id: instance.id, globalId, typeName: entity.typeName, name: value?.kind === "str" ? value.value : undefined,
          editable: value?.kind === "str" || (value?.kind === "unset" && optional), optional,
          description: dv?.kind === "str" ? dv.value : undefined, descriptionOptional: desc?.item.optional ?? false,
          descriptionEditable: !!desc && (dv?.kind === "str" || (dv?.kind === "unset" && desc.item.optional)),
          objectType: ov?.kind === "str" ? ov.value : undefined, objectTypeEditable: !!obj && (ov?.kind === "str" || (ov?.kind === "unset" && obj.item.optional)),
          tag: tv?.kind === "str" ? tv.value : undefined, tagEditable: ifc2x3IsSubtype(entity.typeName, "IFCELEMENT") && !!tag && (tv?.kind === "str" || tv?.kind === "unset"),
          longName: lv?.kind === "str" ? lv.value : undefined, longNameEditable: ifc2x3SupportsLongName(entity.typeName) && !!ln && (lv?.kind === "str" || lv?.kind === "unset"),
        });
      }
      scene = projectIfc2x3(model, undefined, projectProgress);
      const graph = new Ifc2x3GeometryGraph(model.document);
      metresPerUnit = await resolveEarlierMeasurement(graph, work => progress("edition-units", work, graph.length * 68 + 256));
    }
  }
  const rows = new Map(entities.map(row => [row.id, row]));
  for (const [index, edit] of request.replay.entries()) {
    const applied = await change(opened.owner, opened.owner.revision, edit);
    opened.record(applied);
    if ("kind" in applied && (applied.kind === "property"||applied.kind === "property-scalar")) {
    } else if ("kind" in applied) {
      fileName = applied.value;
    } else {
      const row = rows.get(applied.id);
      if (row) { if (applied.field === "longName") row.longName = applied.value ?? undefined; else if (applied.field === "tag") row.tag = applied.value ?? undefined; else if (applied.field === "objectType") row.objectType = applied.value ?? undefined; else if (applied.field === "description") row.description = applied.value ?? undefined; else row.name = applied.value ?? undefined; }
    }
    progress("edition-replay", index + 1, request.replay.length);
  }
  editor = opened;
  worker.postMessage({ kind: "opened", preview: scene && preview(entities, scene, fileName, metresPerUnit), state: state(opened.owner) });
}

worker.onmessage = async ({ data }) => {
  if (busy) {
    worker.postMessage({ kind: "error", message: "An IFC worker request is already active" });
    return;
  }
  busy = true;
  try {
    latest = -Infinity;
    if (data.kind === "detect-ready") { worker.postMessage({ kind: "detect-ready" }); return; }
    if (data.kind === "detect") {
      try {
        let lastHeader = -Infinity;
        const edition = await probeIfcEdition(data.source, text => detectIfcEdition(text, (work,budget) => {
          const now=performance.now(); if(now-lastHeader>=75){lastHeader=now;worker.postMessage({kind:"progress",phase:"edition-header",completed:work,total:budget});} return true;
        }), {progress:(completed,total)=>progress("edition-detect",completed,total)});
        worker.postMessage({kind:"detected",edition});
      } catch (failure) {
        const detail=failure instanceof Error?failure.message:String(failure);
        const reason=ifcEditionFailureReason(failure);
        worker.postMessage({kind:"detect-error",reason,detail});
      }
      return;
    }
    if (data.kind === "open") return await open(data);
    if (!editor || data.revision !== editor.owner.revision) throw new Error("The IFC worker revision changed");
    if(data.kind==="property-scalar-eligibility"){const {revision,requestId,product,set,relation,property,expected}=data;if(typeof requestId!=="string"||!requestId||requestId.length>128||expected!=="IFCBOOLEAN"&&expected!=="IFCINTEGER"&&expected!=="IFCTEXT")throw Error("ifc.scalar.input");worker.postMessage(await editor.owner.checkPrivateScalar(revision,{product,set,relation,property},requestId,expected,progress));} else if (data.kind === "property-eligibility") {
      const {revision,requestId,product,set,relation,property}=data;if(typeof requestId!=="string"||!requestId||requestId.length>128)throw Error("ifc.label.input");
      const result=await editor.owner.checkPrivateLabel(revision,{product,set,relation,property},requestId,progress);worker.postMessage(result);
    } else if (data.kind === "properties") {
      const result=await editor.owner.readProperties(data.revision,data.product,data.requestId,(work,limit)=>progress("edition-properties",work,limit));
      worker.postMessage(result);
    } else if (data.kind === "edit") {
      const applied = await change(editor.owner, data.revision, data.edit);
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
  catch (failure) { worker.postMessage({ kind: "error", message: failure instanceof Error ? failure.message : String(failure), ...(failure instanceof IfcUtf8Error ? {encoding:true} : {}) }); }
  finally { busy = false; }
};
