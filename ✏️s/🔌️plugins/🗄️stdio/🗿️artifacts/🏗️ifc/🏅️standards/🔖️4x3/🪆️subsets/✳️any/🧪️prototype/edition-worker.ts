import {readDepthLengthUnit,type DepthLengthUnit} from "../../../../../🔎️details/✏️edit/depth-length-unit.ts";
import {depthSpan} from "../../../../4️⃣4/🪆️subsets/✳️any/🚪️io/column-depth-source.ts";
import {ifcSourceIdentity} from "./source-identity.ts";
import {planSnapshotBatches,SnapshotBatchFallback} from "./preview-batches.ts";
import {planIdentifierForks,type ForkPlan} from "./earlier-fork-source-plan.ts";
import {readIfc4x3StepWorkerPreview} from "../🚪️io/geometry.ts";
import {IfcStepError} from "../🚪️io/control.ts";
import {IFC_LABEL_MAX_CODE_UNITS,validateLabelPayload,validatePrivateScalar,type PrivateScalarValue} from "../../../../../🔎️details/✏️edit/private_label.ts";
import { hostContinuations } from "@semio-tech/framework-async/continuation";
import { LengthUnitWork, DEFAULT_LENGTH_UNIT_LIMITS, ifcSiLengthPrefixPower } from "../../../../../📐️geometry/📏️units/🟦️.ts";
import type { GeometryGraph } from "../../../../../📐️geometry/📖️graph/🟦️.ts";
import {openOwnedCardinalEvidence} from "./ifc-earlier-composite-open.ts";
import {projectSelected,projectControlled as projectSourceOwned} from "../../../../../📐️geometry/🟦️.ts";
import { Ifc4GeometryGraph } from "../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/📖️reader/🟦️.ts";
import { Ifc2x3GeometryGraph } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📐️geometry/📖️reader/🟦️.ts";
import { decodeIfc4 } from "../../../../4️⃣4/🪆️subsets/✳️any/🚪️io/🟦️.ts";
import { Ifc4NameOwner, ifc4SupportsLongName } from "../../../../4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts";
import { ifc4AttributeDeclarations, ifc4IsSubtype } from "../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📚️catalog/🟦️.ts";
import { projectControlled as projectIfc4, type GeometryScene } from "../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/🟦️.ts";
import { decodeIfc2x3 } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🚪️io/🟦️.ts";
import type { Part21Value } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🟦️.ts";
import { Ifc2x3NameOwner, ifc2x3SupportsLongName } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts";
import { ifc2x3AttributeDeclarations, ifc2x3IsSubtype } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📚️catalog/🟦️.ts";
import { projectControlled as projectIfc2x3 } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📐️geometry/🟦️.ts";
import { projectEarlierIfcSpatial } from "./edition-spatial.ts";
import { exportEarlierIfcSource } from "./edition-source.ts";
import {materialReplacementSpans} from "../../../../4️⃣4/🪆️subsets/✳️any/🚪️io/material-replace-source.ts";
import {materialReplacementSpans as materialReplacementSpans2} from "../../../../🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/material-replace-source.ts";
import { writeIfcStepValue } from "../🚪️io/step-values.ts";
import type { IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import type { SpatialIndex } from "./spatial-index.ts";
import { detectIfcEdition, probeIfcEdition, ifcEditionFailureReason } from "./edition.ts";
import { IfcUtf8Error, readIfcUtf8 } from "../🚪️io/control.ts";
import type { ForkChange, EditionChange, EditionEdit, EditionEditState, EditionEntity, EditionMessage, EditionPreview, EditionRequest } from "./edition.ts";

type PreviewLength=Pick<EditionPreview,"metresPerUnit"|"declaredSiLength">;

async function resolveEarlierMeasurement<V>(graph: GeometryGraph<V>, progress: (work: number) => void = () => {}, signal?: AbortSignal): Promise<PreviewLength | undefined> {
 if (!Number.isSafeInteger(graph.length) || graph.length < 1 || graph.length > DEFAULT_LENGTH_UNIT_LIMITS.entities) return undefined;
 signal?.throwIfAborted();
 const source = graph.sourceIdentity(), length = graph.length, index = new Map<bigint, number>();
 const declaredRoots = new Set<bigint>(), mapOrdinals: number[] = [];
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
   if (entity.name === "IFCMAPPEDITEM" || entity.name === "IFCREPRESENTATIONMAP") { if (graph.standard !== "IFC2X3") return undefined; mapOrdinals.push(i); }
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
  if (graph.standard === "IFC2X3") {
   if (!(graph instanceof Ifc2x3GeometryGraph)) return undefined;
   const lookup = (id: bigint | undefined) => id === undefined ? undefined : graph.entity(index.get(id) ?? -1);
   const reference = (value: V | undefined) => graph.values.reference(value);
   const unset = (value: V | undefined) => value !== undefined && graph.values.unset(value);
   const exactIdentity = (value: V | undefined, expected: 0 | 1): boolean => {
    const raw = value as unknown as Part21Value | undefined;
    if (raw?.kind === "int") return raw.value === BigInt(expected);
    if (raw?.kind !== "real") return false;
    const decimal = raw.value, coefficient = decimal.coefficient, exponent = decimal.exponent ?? 0;
    if (typeof coefficient !== "string" || coefficient.length < 1 || coefficient.length > 4096 || !/^\d+$/.test(coefficient) || !Number.isSafeInteger(decimal.scale) || decimal.scale < 0 || !Number.isSafeInteger(exponent)) return false;
    if (expected === 0) return /^0+$/.test(coefficient);
    const digits = coefficient.replace(/^0+/, "");
    return !decimal.negative && /^10*$/.test(digits) && exponent - decimal.scale + digits.length - 1 === 0;
   };
   const zeroPoint = (id: bigint | undefined): boolean => {
    const point = lookup(id), coordinates = graph.values.aggregate(point?.args[0]);
    return !!point && point.constituentCount === 1 && point.name === "IFCCARTESIANPOINT" && point.args.length === 1 && !!coordinates && coordinates.length === 3 && coordinates.every(value => exactIdentity(value, 0));
   };
   const maps = new Map<bigint, bigint[]>(), states = new Map<bigint, number>();
   let mappingWork = 0; const mappingLimit = Math.min(length * 64 + 256, DEFAULT_LENGTH_UNIT_LIMITS.references);
   try {
    for (const i of mapOrdinals) {
     const entity = graph.entity(i); if (!entity) return undefined;
     if (entity.name === "IFCREPRESENTATIONMAP") {
      if (entity.constituentCount !== 1 || entity.args.length !== 2) return undefined;
      const axis = lookup(reference(entity.args[0])), representation = lookup(reference(entity.args[1]));
      if (!axis || axis.constituentCount !== 1 || axis.name !== "IFCAXIS2PLACEMENT3D" || axis.args.length !== 3 || !zeroPoint(reference(axis.args[0])) || !unset(axis.args[1]) || !unset(axis.args[2]) || !representation || representation.constituentCount !== 1 || !["IFCSHAPEREPRESENTATION", "IFCSHAPEMODEL"].includes(representation.name)) return undefined;
      const items = graph.values.aggregate(representation.args[3]); if (!items?.length) return undefined;
      const children: bigint[] = [];
      for (const value of items) {
       if (++mappingWork > mappingLimit) return undefined;
       const child = lookup(reference(value)); if (!child || child.constituentCount !== 1) return undefined;
       if (child.name === "IFCMAPPEDITEM") { const id = reference(child.args[0]); if (id === undefined) return undefined; children.push(id); }
       const pending = checkpoint(); if (pending) await pending;
      }
      maps.set(entity.id, children);
     } else if (entity.name === "IFCMAPPEDITEM") {
      if (entity.constituentCount !== 1 || entity.args.length !== 2) return undefined;
      const map = lookup(reference(entity.args[0])), target = lookup(reference(entity.args[1]));
      if (!map || map.constituentCount !== 1 || map.name !== "IFCREPRESENTATIONMAP" || !target || target.constituentCount !== 1 || target.name !== "IFCCARTESIANTRANSFORMATIONOPERATOR3D" || target.args.length !== 5 || !unset(target.args[0]) || !unset(target.args[1]) || !zeroPoint(reference(target.args[2])) || !(unset(target.args[3]) || exactIdentity(target.args[3], 1)) || !unset(target.args[4])) return undefined;
     }
     const pending = checkpoint(); if (pending) await pending;
    }
    for (const root of maps.keys()) {
     if (states.get(root) === 2) continue;
     const stack: {id: bigint; next: number}[] = [{id: root, next: 0}]; states.set(root, 1);
     while (stack.length) {
      if (++mappingWork > mappingLimit || stack.length > DEFAULT_LENGTH_UNIT_LIMITS.depth) return undefined;
      const top = stack[stack.length - 1]!, children = maps.get(top.id); if (!children) return undefined;
      if (top.next === children.length) { states.set(top.id, 2); stack.pop(); }
      else { const child = children[top.next++]!, state = states.get(child); if (state === 1 || !maps.has(child)) return undefined; if (state !== 2) { states.set(child, 1); stack.push({id: child, next: 0}); } }
      const pending = checkpoint(); if (pending) await pending;
     }
    }
   } finally {
    for (const lookup of [maps, states]) for (const id of lookup.keys()) { lookup.delete(id); if (++mappingWork % slice === 0) await hostContinuations.yieldContinuation(); }
   }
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
   if (result.status === "resolved") {
    const metresPerUnit=result.metresPerUnit;
    if(graph.standard!=="IFC4")return {metresPerUnit};
    const ordinal=index.get(BigInt(result.unit)),declared=ordinal===undefined?undefined:graph.entity(ordinal);
    if(declared?.name!=="IFCSIUNIT"||declared.constituentCount!==1)return {metresPerUnit};
    const prefix=declared.args[2],scale10=ifcSiLengthPrefixPower(graph.values.unset(prefix)?null:graph.values.enumeration(prefix));
    const unit=readDepthLengthUnit({kind:"si",scale10});
    return unit?.kind==="si"&&10**unit.scale10===metresPerUnit?{metresPerUnit,declaredSiLength:unit}:{metresPerUnit};
   }
   if (result.status !== "pending") return undefined;
   progress(work += slice);
   await hostContinuations.yieldContinuation();
  }
 } finally {
  if (unit) while (!unit.close(slice)) await hostContinuations.yieldContinuation();
  let retired = 0;
  while (mapOrdinals.length) { mapOrdinals.pop(); if (++retired % slice === 0) await hostContinuations.yieldContinuation(); }
  for (const lookup of [index, declaredRoots]) {
   for (const id of lookup.keys()) {
    lookup.delete(id);
    if (++retired % slice === 0) await hostContinuations.yieldContinuation();
   }
  }
 }
}

let snapshotAck:{sequence:number;resolve:()=>void}|undefined;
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
    checkPrivateScalar(revision:string,request:{product:bigint;set:bigint;relation:bigint;property:bigint},requestId:string,expected:"IFCBOOLEAN"|"IFCLOGICAL"|"IFCINTEGER"|"IFCTEXT"|"IFCREAL"|"IFCPOSITIVELENGTHMEASURE"|"IFCCOUNTMEASURE"|"IFCLENGTHMEASURE"|"IFCAREAMEASURE"|"IFCVOLUMEMEASURE"|"IFCPLANEANGLEMEASURE"|"IFCTHERMODYNAMICTEMPERATUREMEASURE"|"IFCMASSMEASURE"|"IFCNORMALISEDRATIOMEASURE"|"IFCIDENTIFIER"|"IFCQUANTITYLENGTH"|"IFCQUANTITYAREA"|"IFCQUANTITYVOLUME",progress:(phase:string,work:number,limit:number)=>void):Promise<Extract<EditionMessage,{kind:"property-scalar-eligibility"}>>;
    inspectOccurrenceMaterial?(revision:string,occurrence:bigint,requestId:string,control:PropertyWorkControl):Promise<Extract<EditionMessage,{kind:"occurrence-material"}>>;
    inspectInheritedTypeMaterial?(revision:string,occurrence:bigint,requestId:string,control:PropertyWorkControl):Promise<Extract<EditionMessage,{kind:"inherited-material"}>>;
    inspectTypeLayerDisplay?(revision:string,type:bigint,requestId:string,control:PropertyWorkControl):Promise<Extract<EditionMessage,{kind:"type-layer-display"}>>;
    inspectTypeMaterialDisplay?(revision:string,type:bigint,requestId:string,control:PropertyWorkControl):Promise<Extract<EditionMessage,{kind:"type-material-display"}>>;
    inspectPrivateTypeMaterial?(revision:string,type:bigint,requestId:string,control:PropertyWorkControl):Promise<Extract<EditionMessage,{kind:"type-material-eligibility"}>>;
    inspectColumnDepth?(revision:string,product:bigint,control:PropertyWorkControl):Promise<{revision:string;product:bigint;solid:bigint;representation:bigint;value:string;unit:DepthLengthUnit;editScope:"depth"|"quantities"|"read-only"}>;
    prepareColumnDepth?(revision:string,request:{product:bigint;value:string},control:PropertyWorkControl):Promise<{product:bigint;representation:bigint;scene:GeometryScene;unchanged:true}|{product:bigint;solid:bigint;representation:bigint;sourceOriginal:string;scene:GeometryScene;token:string}>;
    depthHistoryPending?(direction:"undo"|"redo"):boolean;
    prepareColumnDepthHistory?(revision:string,direction:"undo"|"redo",control:PropertyWorkControl):Promise<{nonDepth:true}|{product:bigint;solid:bigint;representation:bigint;sourceOriginal:string;scene:GeometryScene;token:string}>;
    commitColumnDepth?(revision:string,token:string,control:PropertyWorkControl):Promise<EditionChange>;
    setColumnDepth?(revision:string,request:Extract<EditionEdit,{kind:"setColumnDepth"}>,control:PropertyWorkControl):Promise<EditionChange>;
    replaceOccurrenceMaterial?(revision:string,request:Extract<EditionEdit,{kind:"replaceOccurrenceMaterial"}>,control:PropertyWorkControl):Promise<EditionChange>;
    setPrivateTypeMaterial?(revision:string,request:Extract<EditionEdit,{kind:"setPrivateTypeMaterial"}>,control:PropertyWorkControl):Promise<EditionChange>;
    inspectLayerUsage?(revision:string,product:bigint,requestId:string,progress:(phase:string,work:number,limit:number)=>void):Promise<Extract<EditionMessage,{kind:"layer-usage"}>>;
    inspectPrivateMaterial?(revision:string,product:bigint,requestId:string,progress:(phase:string,work:number,limit:number)=>void):Promise<Extract<EditionMessage,{kind:"material-eligibility"}>>;
    setPrivateMaterial?(revision:string,request:Extract<EditionEdit,{kind:"setPrivateMaterial"}>,control:PropertyWorkControl):Promise<EditionChange>;
    setPrivateTypeLabel?(revision:string,request:Extract<EditionEdit,{kind:"setPrivateTypeLabel"}>,control:PropertyWorkControl):Promise<EditionChange>;
    checkPrivateTypeLabel?(revision:string,request:{type:bigint;set:bigint;property:bigint},requestId:string,control:PropertyWorkControl):Promise<Extract<EditionMessage,{kind:"type-property-eligibility"}>>;
    setPrivateLabel(revision: string, request: Extract<EditionEdit, {kind:"setPrivateLabel"}>, control: PropertyWorkControl): Promise<EditionChange>;
    replayPrivateLabel?(revision: string, request: Extract<EditionEdit, {kind:"setPrivateLabel"}>, control: PropertyWorkControl): Promise<EditionChange>;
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
  fork?: (revision:string,edit:Extract<EditionEdit,{kind:"forkIdentifier"}>,control:PropertyWorkControl)=>Promise<ForkChange>;
  isForked?:(id:bigint)=>boolean;
  preflightCloneEdit?:(revision:string,id:bigint,value:string,control:PropertyWorkControl)=>Promise<void>;
  export: () => Promise<Blob>;
  record: (change: EditionChange) => void;
  spatial: () => SpatialIndex;
};

let editor: Editor | undefined;
let editorEdition: "IFC4" | "IFC2X3" | undefined;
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

async function change(editor: Editor, revision: string, edit: EditionEdit, replaying=false): Promise<EditionChange> {
  const owner=editor.owner;
  const control:PropertyWorkControl={signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress};
  if(edit.kind!=="setWallDepth"&&edit.kind!=="undo"&&edit.kind!=="redo"&&Object.entries(edit).some(([key,value])=>key!=="product"&&typeof value==="bigint"&&(owner as any).railScalarProtected?.(value)))throw Error("ifc.wall-depth.conflict");
  if(!replaying&&(edit.kind==="undo"||edit.kind==="redo")&&(owner as any).depthHistoryPendingRail?.(edit.kind))throw Error("ifc.wall-depth.staging-required");
  if(edit.kind==="setWallDepth"){if(!replaying||!(owner as any).setWallDepth||Object.keys(edit).length!==3||typeof edit.product!=="bigint"||edit.product<1n||edit.product>18446744073709551615n||typeof edit.value!=="string"||edit.value.length>128)throw Error("ifc.wall-depth.staging-required");return await (owner as any).setWallDepth(revision,edit,control)}
  if(edit.kind==="setColumnDepth"){if(!replaying||!owner.setColumnDepth||Object.keys(edit).length!==3||typeof edit.product!=="bigint"||edit.product<1n||typeof edit.value!=="string")throw Error("ifc.depth.staging-required");return await owner.setColumnDepth(revision,edit,control)}
  if(!replaying&&(edit.kind==="undo"||edit.kind==="redo")&&owner.depthHistoryPending?.(edit.kind))throw Error("ifc.depth.staging-required");
  if(edit.kind==="replaceOccurrenceMaterial"){const ids=[edit.product,edit.relation,edit.original,edit.replacement];if(!owner.replaceOccurrenceMaterial||Object.keys(edit).length!==5||ids.some(id=>typeof id!=="bigint"||id<1n||id>18446744073709551615n)||new Set(ids).size!==4)throw Error("ifc.material-replace.input");return await owner.replaceOccurrenceMaterial(revision,edit,control)}
  if(edit.kind==="setPrivateTypeMaterial"){if(!owner.setPrivateTypeMaterial||Object.keys(edit).length!==5||![edit.type,edit.relation,edit.material].every(id=>typeof id==="bigint"&&id>0n)||new Set([edit.type,edit.relation,edit.material]).size!==3||typeof edit.value!=="string")throw Error("ifc.type-material.input");const value=validateLabelPayload({value:edit.value},"IFC4");if(!value.trim()||[...value].length>255)throw Error("ifc.type-material.value");const encoded=writeIfcStepValue({kind:"string",value});if(new TextEncoder().encode(encoded.slice(1,-1)).byteLength>32767)throw Error("ifc.type-material.length");return await owner.setPrivateTypeMaterial(revision,{...edit,value},control)}
  if(edit.kind==="setPrivateMaterial"){if(!owner.setPrivateMaterial||Object.keys(edit).length!==5||![edit.product,edit.relation,edit.material].every(id=>typeof id==="bigint"&&id>0n)||new Set([edit.product,edit.relation,edit.material]).size!==3||typeof edit.value!=="string")throw Error("ifc.material.input");const value=validateLabelPayload({value:edit.value},"IFC2X3");if(!value.trim())throw Error("ifc.material.name");const encoded=writeIfcStepValue({kind:"string",value});if(new TextEncoder().encode(encoded.slice(1,-1)).byteLength>32767)throw Error("ifc.material.length");return await owner.setPrivateMaterial(revision,{...edit,value},control)}
  if(edit.kind==="setPrivateTypeLabel"){if(!owner.setPrivateTypeLabel||Object.keys(edit).length!==5||![edit.type,edit.set,edit.property].every(id=>typeof id==="bigint"&&id>0n)||typeof edit.value!=="string")throw Error("ifc.type-label.input");validateLabelPayload({value:edit.value},"IFC4");return await owner.setPrivateTypeLabel(revision,edit,control);}
  if(edit.kind==="forkIdentifier"){if(!editor.fork||Object.keys(edit).length!==6||![edit.product,edit.relation,edit.set,edit.property].every(id=>typeof id==="bigint"&&id>0n)||typeof edit.value!=="string"||edit.value.length>32767||!edit.value.isWellFormed())throw Error("ifc.fork.input");const encoded=writeIfcStepValue({kind:"string",value:edit.value});if(new TextEncoder().encode(encoded.slice(1,-1)).byteLength>32767)throw Error("ifc.fork.exchange-length");return await editor.fork(revision,edit,control)}
  if(("id" in edit&&editor.isForked?.(edit.id))||(edit.kind==="setPrivateLabel"&&editor.isForked?.(edit.property))||(edit.kind==="setPrivateScalar"&&editor.isForked?.(edit.property)&&edit.value.kind!=="identifier"))throw Error("ifc.fork.new-property-edit");
  if(edit.kind==="setPrivateScalar"){if(Object.keys(edit).length!==6||![edit.product,edit.set,edit.relation,edit.property].every(id=>typeof id==="bigint"&&id>0n))throw Error("ifc.scalar.input");const value=validatePrivateScalar(edit.value);if(value.kind==="text"||value.kind==="identifier"){const encoded=writeIfcStepValue({kind:"string",value:value.value});if(new TextEncoder().encode(encoded.slice(1,-1)).byteLength>32767)throw Error("ifc.text.exchange-length");}if(value.kind==="identifier"&&editor.isForked?.(edit.property)){if(!editor.preflightCloneEdit)throw Error("ifc.fork.authority");await editor.preflightCloneEdit(revision,edit.property,value.value,control)}return await owner.setPrivateScalar(revision,{...edit,value},control);}
  if(edit.kind==="setPrivateLabel"){if(Object.keys(edit).length!==6||![edit.product,edit.set,edit.relation,edit.property].every(id=>typeof id==="bigint"&&id>0n)||typeof edit.value!=="string")throw Error("ifc.label.input");if(edit.value.length>IFC_LABEL_MAX_CODE_UNITS)throw Error("ifc.label.length");validateLabelPayload({value:edit.value});const encoded=writeIfcStepValue({kind:"string",value:edit.value});if(new TextEncoder().encode(encoded.slice(1,-1)).byteLength>32767)throw Error("ifc.label.exchange-length");return await (replaying&&owner.replayPrivateLabel?owner.replayPrivateLabel(revision,edit,control):owner.setPrivateLabel(revision,edit,control));}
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

function preview(entities: EditionEntity[], scene: GeometryScene, fileName?: string, measurement?: PreviewLength): EditionPreview {
  const meshes = scene.meshes.map(mesh => ({
    entityId: mesh.representation, productId: mesh.product, name: mesh.label,
    positions: mesh.vertices, indices: mesh.triangles.flat(),
  }));
  const findings = scene.issues.map(issue => ({ code: "geometry.preview", severity: "warning" as const, message: issue.reason, entityIds: [issue.entity] }));
  return { entities, meshes, findings, limited: scene.status !== "complete", fileName, ...measurement };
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

async function readSource(original:Blob){
  return readIfcUtf8(original.stream(),original.size,{progress:event=>progress(event.phase,event.completed,event.total)});
}

async function prepareEarlier(request:Extract<EditionRequest,{kind:"open"}>,source:string){
  if (request.replay.length > 16_384) throw new Error("IFC edit history limit reached");
  const original=request.source;
  const railFields=new Map<bigint,{start:number;end:number;before:string;after:string}>();
  const depthChanges=new Map<bigint,{value:string;sourceOriginal:string}>();
  const materialChanges=new Map<bigint,{product:bigint;relation:bigint;original:bigint;replacement:bigint}>();
  const nameChanges = new Map<bigint, string | null>();
  const descriptionChanges = new Map<bigint, string | null>();
  const objectChanges = new Map<bigint, string | null>();
  const tagChanges = new Map<bigint, string | null>();
  const longNameChanges = new Map<bigint, string | null>();
  const labelChanges = new Map<bigint, {slot:number;value:string}>();
  const scalarChanges = new Map<bigint,{slot:number;value:PrivateScalarValue}>();
  let fileNameChange: string | undefined;const activeForks=new Map<bigint,ForkChange>();
  const record = (applied: EditionChange) => {
    if("kind" in applied&&(applied.kind==="wall-depth"||applied.kind==="column-depth")&&"fields" in applied){for(const f of (applied as typeof applied & {fields:readonly {id:bigint;before:string;after:string;start:number;end:number}[]}).fields){const existing=railFields.get(f.id);if(existing)existing.after=f.after;else railFields.set(f.id,{start:f.start,end:f.end,before:f.before,after:f.after})}}
    else if("kind" in applied&&(applied.kind==="column-depth"||applied.kind==="wall-depth")){if(!applied.unchanged){if(applied.value===applied.sourceOriginal)depthChanges.delete(applied.id);else{if(!depthChanges.has(applied.id)&&depthChanges.size>=32)throw Error("ifc.depth.capacity");depthChanges.set(applied.id,{value:applied.value,sourceOriginal:applied.sourceOriginal})}}}
    else if("kind" in applied&&applied.kind==="material-replacement"){if(applied.value===applied.sourceOriginal)materialChanges.delete(applied.relation);else materialChanges.set(applied.relation,{product:applied.product,relation:applied.relation,original:applied.sourceOriginal,replacement:applied.value})}
    else if ("kind" in applied && applied.kind === "type-material"){if(!applied.unchanged)nameChanges.set(applied.id,applied.value)}
    else if ("kind" in applied && applied.kind === "material-name"){if(!applied.unchanged)nameChanges.set(applied.id,applied.value)}
    else if ("kind" in applied && applied.kind === "fork-property"){if(!applied.unchanged){if(typeof applied.newProperty!=="bigint")throw Error("ifc.fork.identity");if(applied.direction==="undo"){scalarChanges.delete(applied.newProperty);activeForks.delete(applied.newProperty)}else activeForks.set(applied.newProperty,applied);}}
    else if ("kind" in applied && applied.kind === "property-scalar") {if(!applied.unchanged)scalarChanges.set(applied.id,{slot:applied.slot,value:applied.value});}
    else if ("kind" in applied && (applied.kind === "property"||applied.kind === "type-property")) {if(!applied.unchanged)labelChanges.set(applied.id,{slot:applied.slot,value:applied.value});}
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
  const openComposite=async(edition:"IFC4"|"IFC2X3")=>{
    if(!request.preview||source.length>1_000_000||!/IFCCOMPOSITECURVE/i.test(source)||!/IFCARBITRARYPROFILEDEFWITHVOIDS/i.test(source))return;
    return await openOwnedCardinalEvidence(source,edition,undefined,{yieldNow:()=>hostContinuations.yieldContinuation(),progress:event=>progress(event.phase,event.completed,event.total),decodeProgress:(work,budget)=>progress("edition-parse",work,budget)});
  };
  let scene: GeometryScene | undefined;
  let measurement: PreviewLength | undefined;
  let opened: Editor;
  let fileName: string | undefined;
  if (request.edition === "IFC4") {
    const composite=await openComposite("IFC4"),ordinary=composite?undefined:Ifc4NameOwner.openSource(source, options);
    const owner=(composite?.owner??ordinary!.owner) as Ifc4NameOwner,model=(composite?.model??ordinary!.model) as ReturnType<typeof Ifc4NameOwner.openSource>["model"];
    const headerName = model.header.fileName[0];
    if (headerName?.kind === "string") fileName = headerName.value;
    opened = { owner, record,
      export: async () => {const extra=await materialReplacementSpans(source,[...materialChanges.values()],outputControl);for(const f of railFields.values()){if(f.after===f.before)continue;if(source.slice(f.start,f.end)!==f.before)throw Error("ifc.wall-depth.source");extra.push({start:f.start,end:f.end,text:f.after})}for(const [id,change] of depthChanges){const span=await depthSpan(source,id,{signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress});if(span.raw!==change.sourceOriginal)throw Error("ifc.depth.source");extra.push({start:span.start,end:span.end,text:change.value})}return await exportEarlierIfcSource(original, source,
        sourceSlots(model.entities.length, index => { const entity = model.entities[index]!; return entity.complex?.length ? undefined : { id: entity.id, typeName: entity.name }; }, ifc4AttributeDeclarations, nameChanges, descriptionChanges, objectChanges, tagChanges, longNameChanges),
        fileNameChange, outputControl, labelChanges, scalarChanges,extra)},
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
          id: entity.id, globalId, typeName: entity.name, columnDepthSimple:entity.name==="IFCCOLUMN"&&owner.columnDepthSimple?.(entity.id)===true, materialType:!entity.complex?.length && ifc4IsSubtype(entity.name,"IFCTYPEOBJECT"), materialOccurrence:!entity.complex?.length && ifc4IsSubtype(entity.name,"IFCOBJECT") && !ifc4IsSubtype(entity.name,"IFCTYPEOBJECT"), name: value?.kind === "string" ? value.value : undefined,
          editable: !entity.complex?.length && (value?.kind === "string" || (value?.kind === "unset" && optional)), optional,
          description: dv?.kind === "string" ? dv.value : undefined, descriptionOptional: desc?.item.optional ?? false,
          descriptionEditable: !entity.complex?.length && !!desc && (dv?.kind === "string" || (dv?.kind === "unset" && desc.item.optional)),
          objectType: ov?.kind === "string" ? ov.value : undefined, objectTypeEditable: !entity.complex?.length && !!obj && (ov?.kind === "string" || (ov?.kind === "unset" && obj.item.optional)),
          tag: tv?.kind === "string" ? tv.value : undefined, tagEditable: !entity.complex?.length && ifc4IsSubtype(entity.name, "IFCELEMENT") && !!tag && (tv?.kind === "string" || tv?.kind === "unset"),
          longName: lv?.kind === "string" ? lv.value : undefined, longNameEditable: !entity.complex?.length && ifc4SupportsLongName(entity.name) && !!ln && (lv?.kind === "string" || lv?.kind === "unset"),
        });
      }
      scene = composite?projectSourceOwned(composite.graph as Ifc4GeometryGraph,undefined,projectProgress,composite.capability):projectIfc4(model, undefined, projectProgress);
      const graph = new Ifc4GeometryGraph(model);
      measurement = await resolveEarlierMeasurement(graph, work => progress("edition-units", work, graph.length * 68 + 256));
    }
  } else {
    const composite=await openComposite("IFC2X3"),ordinary=composite?undefined:Ifc2x3NameOwner.openSource(source,options),model=(composite?.model??ordinary!.model) as ReturnType<typeof decodeIfc2x3>;
    const headerName = model.document.header.fileName[0];
    if (headerName?.kind === "str") fileName = headerName.value;
    const owner=(composite?.owner??ordinary!.owner) as Ifc2x3NameOwner;
    const renderOwned=async(candidate?:ForkChange,signal?:AbortSignal,override?:{id:bigint;value:string})=>{
      const c={...outputControl,signal},forks=new Map(activeForks),scalars=new Map(scalarChanges),plans:ForkPlan[]=[];
      if(candidate){if(typeof candidate.newProperty!=="bigint"||forks.has(candidate.newProperty))throw Error("ifc.fork.identity");forks.set(candidate.newProperty,candidate)}
      if(override&&!forks.has(override.id))throw Error("ifc.fork.stale");
      for(const [id,fork] of forks){signal?.throwIfAborted();const clone=scalars.get(id);if(clone&&(clone.slot!==2||clone.value.kind!=="identifier"))throw Error("ifc.fork.source");const after=override?.id===id?override.value:clone?(clone.value as Extract<PrivateScalarValue,{kind:"identifier"}>).value:fork.after;scalars.delete(id);plans.push({...fork,after} as ForkPlan)}
      const extra=[...await planIdentifierForks(source,plans,c),...await materialReplacementSpans2(source,[...materialChanges.values()],c)];for(const [id,change] of depthChanges){const span=await depthSpan(source,id,{signal:signal??new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress});if(span.raw!==change.sourceOriginal)throw Error("ifc.depth.source");extra.push({start:span.start,end:span.end,text:change.value})}return await exportEarlierIfcSource(original,source,sourceSlots(model.document.instances.length,index=>{const instance=model.document.instances[index]!;return instance.entities.length===1?{id:instance.id,typeName:instance.entities[0]!.typeName}:undefined},ifc2x3AttributeDeclarations,nameChanges,descriptionChanges,objectChanges,tagChanges,longNameChanges),fileNameChange,c,labelChanges,scalars,extra)
    };
    opened={owner,record,export:()=>renderOwned(),isForked:id=>activeForks.has(id),preflightCloneEdit:async(revision,id,value,control)=>{if(owner.revision!==revision||!activeForks.has(id))throw Error("ifc.fork.stale");await renderOwned(undefined,control.signal,{id,value});control.signal.throwIfAborted();if(owner.revision!==revision)throw Error("ifc.fork.stale")},fork:async(revision,edit,control)=>{if(nameChanges.has(edit.property)||descriptionChanges.has(edit.property)||objectChanges.has(edit.property)||tagChanges.has(edit.property)||longNameChanges.has(edit.property)||labelChanges.has(edit.property)||scalarChanges.has(edit.property))throw Error("ifc.fork.modified-source");const prepared=await owner.prepareIdentifierFork(revision,edit,control),preview=prepared.preview;if(preview.unchanged)return preview;if(activeForks.size>=64)throw Error("ifc.fork.capacity");if(!prepared.token||typeof preview.newProperty!=="bigint")throw Error("ifc.fork.authority");await renderOwned(preview,control.signal);control.signal.throwIfAborted();if(owner.revision!==revision)throw Error("ifc.fork.stale");return await owner.commitIdentifierFork(revision,prepared.token,control)},spatial:()=>projectEarlierIfcSpatial("IFC2X3",model,progress)};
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
      scene = composite?projectSourceOwned(composite.graph as Ifc2x3GeometryGraph,undefined,projectProgress,composite.capability):projectIfc2x3(model, undefined, projectProgress);
      const graph = new Ifc2x3GeometryGraph(model.document);
      measurement = await resolveEarlierMeasurement(graph, work => progress("edition-units", work, graph.length * 68 + 256));
    }
  }
  const rows = new Map(entities.map(row => [row.id, row]));
  for (const [index, edit] of request.replay.entries()) {
    const applied = await change(opened, opened.owner.revision, edit,true);
    if("kind" in applied&&(applied.kind==="column-depth"||applied.kind==="wall-depth"||applied.kind==="type-property"||applied.kind==="property"||applied.kind==="property-scalar"||applied.kind==="fork-property")&&applied.unchanged)throw Error("ifc.scalar.noop-replay");
    opened.record(applied);
    if("kind" in applied&&(applied.kind==="column-depth"||applied.kind==="wall-depth")){if(scene){const matches=scene.meshes.filter(mesh=>mesh.product===applied.product);if(matches.length>1||matches.length===1&&matches[0]!.representation!==applied.representation)throw Error("ifc.depth.replay-scene");if(matches.length===1)scene={...scene,meshes:scene.meshes.map(mesh=>mesh===matches[0]?applied.scene.meshes[0]!:mesh)}}}
    else if ("kind" in applied && (applied.kind === "type-property"||applied.kind === "property"||applied.kind === "property-scalar"||applied.kind === "fork-property"||applied.kind === "material-replacement")) {
    } else if ("kind" in applied) {
      fileName = applied.value;
    } else {
      const row = rows.get(applied.id);
      if (row) { if (applied.field === "longName") row.longName = applied.value ?? undefined; else if (applied.field === "tag") row.tag = applied.value ?? undefined; else if (applied.field === "objectType") row.objectType = applied.value ?? undefined; else if (applied.field === "description") row.description = applied.value ?? undefined; else row.name = applied.value ?? undefined; }
    }
    progress("edition-replay", index + 1, request.replay.length);
  }
  return {opened,preview:scene&&preview(entities,scene,fileName,measurement)};
}

async function open(request:Extract<EditionRequest,{kind:"open"}>){
  const prepared=await prepareEarlier(request,await readSource(request.source));
  editor=prepared.opened;editorEdition=request.edition;
  worker.postMessage({kind:"opened",preview:prepared.preview,state:state(editor.owner)});
}

async function selectedSource(data:Extract<EditionRequest,{kind:"selected-source"}>){
  const original=await readSource(data.source);
  if(detectIfcEdition(original)!==data.edition)throw Error("ifc.selected.edition");
  if(!data.replay?.length)return original;
  const prepared=await prepareEarlier({kind:"open",edition:data.edition,source:data.source,preview:false,replay:data.replay},original);
  return readSource(await prepared.opened.export());
}

worker.onmessage = async ({ data }) => {
  if(!data||typeof data!=="object"||Array.isArray(data)||typeof data.kind!=="string"){
    worker.postMessage({kind:"error",message:"ifc.worker.input"});
    return;
  }
  if(data.kind==="ifc4x3-ack") {if(snapshotAck&&data.sequence===snapshotAck.sequence){const resolve=snapshotAck.resolve;snapshotAck=undefined;resolve();}return;}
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
    if(data.kind==="ifc4x3-preview"){
      try{
        const source=data.source,result=await readIfc4x3StepWorkerPreview(source),sourceIdentity=data.sourceIdentity?await ifcSourceIdentity(source):undefined;
        let plan:Awaited<ReturnType<typeof planSnapshotBatches>>;
        try{plan=await planSnapshotBatches(result.snapshot,{nodes:32768,edges:65536,chars:400000},{related:result.geometry,yieldControl:()=>hostContinuations.yieldContinuation()});}
        catch(failure){if(failure instanceof SnapshotBatchFallback){worker.postMessage({kind:"ifc4x3-preview",...result,...sourceIdentity?{sourceIdentity}:{}});return;}throw failure;}
        const send=async(message:EditionMessage,sequence:number)=>{const wait=new Promise<void>(resolve=>{snapshotAck={sequence,resolve}});worker.postMessage(message);await wait};
        await send({kind:"ifc4x3-header",header:result.snapshot.header,count:result.snapshot.entities.length,batches:plan.batches.length},-1);
        for(let sequence=0;sequence<plan.batches.length;sequence++){const [start,end]=plan.batches[sequence]!;await send({kind:"ifc4x3-batch",sequence,start,entities:result.snapshot.entities.slice(start,end)},sequence);}
        worker.postMessage({kind:"ifc4x3-complete",geometry:result.geometry,...sourceIdentity?{sourceIdentity}:{}});
      }catch(failure){
        worker.postMessage({kind:"ifc4x3-error",message:failure instanceof Error?failure.message:String(failure),
          ...(failure instanceof IfcStepError?{code:failure.code,offset:failure.offset}:{})});
      }
      return;
    }
    if(data.kind==="selected-source"){
      if(typeof data.product!=="bigint"||data.product<=0n||data.product>18446744073709551615n||typeof data.requestId!=="string"||!data.requestId||data.requestId.length>128||typeof data.revision!=="string"||!data.revision||(data.edition!=="IFC4"&&data.edition!=="IFC2X3")||!(data.source instanceof Blob)||(data.replay!==undefined&&(!Array.isArray(data.replay)||data.replay.length>16_384)))throw Error("ifc.selected.input");
      const source=await selectedSource(data);
      const options={progress:(work:number,budget:number)=>{progress("edition-parse",work,budget);return true}};
      const report=({work,budget}:{work:number;budget:number})=>{progress("prototype-preview",work,budget);return "continue" as const};
      const scene=data.edition==="IFC4"?projectSelected(data.product,new Ifc4GeometryGraph(decodeIfc4(source,options)),undefined,report):projectSelected(data.product,new Ifc2x3GeometryGraph(decodeIfc2x3(source,options).document),undefined,report);
      if(scene.status!=="complete"||!scene.meshes.length)throw Error("ifc.selected."+(scene.issues[0]?.reason??scene.status));
      worker.postMessage({kind:"selected-source",product:data.product,revision:data.revision,requestId:data.requestId,preview:preview([],scene)});return;
    }
    if (data.kind === "open") return await open(data);
    if (!editor || data.revision !== editor.owner.revision) throw new Error("The IFC worker revision changed");
    if(data.kind==="wall-depth-inspection"){const o=editor.owner as any;if(!o.inspectWallDepth||typeof data.product!=="bigint"||data.product<1n||data.product>18446744073709551615n||typeof data.requestId!=="string"||!data.requestId||data.requestId.length>128)throw Error("ifc.wall-depth.input");const result=await o.inspectWallDepth(data.revision,data.product,{signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress});const unit=readDepthLengthUnit(editorEdition==="IFC2X3"?{kind:"si",scale10:result.scale10}:editorEdition==="IFC4"?result.unit:undefined);if(!unit)throw Error("ifc.depth.unit");const {scale10:_,unit:__,...inspection}=result;worker.postMessage({kind:"wall-depth-inspection",requestId:data.requestId,...inspection,unit})}else if(data.kind==="prepare-wall-depth-history"){const o=editor.owner as any;if(!o.prepareWallDepthHistory||!(data.direction==="undo"||data.direction==="redo"))throw Error("ifc.wall-depth.input");const prepared=await o.prepareWallDepthHistory(data.revision,data.direction,{signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress});if("scene" in prepared)prepared.scene={...prepared.scene,issues:[]};worker.postMessage({kind:"nonDepth" in prepared?"wall-depth-history-prepared":"wall-depth-prepared",revision:data.revision,...prepared})}else if(data.kind==="prepare-wall-depth"){const o=editor.owner as any;if(!o.prepareWallDepth||typeof data.product!=="bigint"||data.product<1n||data.product>18446744073709551615n||typeof data.value!=="string"||data.value.length>128)throw Error("ifc.wall-depth.input");const prepared=await o.prepareWallDepth(data.revision,{product:data.product,value:data.value},{signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress});prepared.scene={...prepared.scene,issues:[]};worker.postMessage({kind:"wall-depth-prepared",revision:data.revision,...prepared})}else if(data.kind==="commit-wall-depth"){const o=editor.owner as any;if(!o.commitWallDepth||typeof data.token!=="string"||!data.token||data.token.length>128)throw Error("ifc.wall-depth.input");const applied=await o.commitWallDepth(data.revision,data.token,{signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress});applied.scene={...applied.scene,issues:[]};editor.record(applied);const {fields:_,...change}=applied;worker.postMessage({kind:"edited",change,state:state(editor.owner)})}else if(data.kind==="column-depth-inspection"){if(!editor.owner.inspectColumnDepth||typeof data.product!=="bigint"||data.product<1n||data.product>18446744073709551615n||typeof data.requestId!=="string"||!data.requestId||data.requestId.length>128)throw Error("ifc.depth.input");const control={signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress},result=await editor.owner.inspectColumnDepth(data.revision,data.product,control);worker.postMessage({kind:"column-depth-inspection",requestId:data.requestId,...result})}else if(data.kind==="prepare-column-depth-history"){if(data.direction!=="undo"&&data.direction!=="redo")throw Error("ifc.depth.input");const control={signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress},prepared=editor.owner.prepareColumnDepthHistory?await editor.owner.prepareColumnDepthHistory(data.revision,data.direction,control):{nonDepth:true as const};if("nonDepth" in prepared)worker.postMessage({kind:"column-depth-history-prepared",revision:data.revision,...prepared});else worker.postMessage({kind:"column-depth-prepared",revision:data.revision,...prepared})}else if(data.kind==="prepare-column-depth"){if(!editor.owner.prepareColumnDepth||typeof data.product!=="bigint"||data.product<1n||typeof data.value!=="string")throw Error("ifc.depth.input");const control={signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress},prepared=await editor.owner.prepareColumnDepth(data.revision,{product:data.product,value:data.value},control);worker.postMessage({kind:"column-depth-prepared",revision:data.revision,...prepared})}else if(data.kind==="commit-column-depth"){if(!editor.owner.commitColumnDepth||typeof data.token!=="string"||!data.token||data.token.length>128)throw Error("ifc.depth.input");const control={signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress},applied=await editor.owner.commitColumnDepth(data.revision,data.token,control);editor.record(applied);worker.postMessage({kind:"edited",change:applied,state:state(editor.owner)})}else if(data.kind==="type-property-eligibility"){const {revision,requestId,type,set,property}=data;if(!editor.owner.checkPrivateTypeLabel||typeof requestId!=="string"||!requestId||requestId.length>128)throw Error("ifc.type-label.input");const control={signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress};worker.postMessage(await editor.owner.checkPrivateTypeLabel(revision,{type,set,property},requestId,control));} else if(data.kind==="property-scalar-eligibility"){const {revision,requestId,product,set,relation,property,expected}=data;if(typeof requestId!=="string"||!requestId||requestId.length>128||expected!=="IFCBOOLEAN"&&expected!=="IFCLOGICAL"&&expected!=="IFCINTEGER"&&expected!=="IFCTEXT"&&expected!=="IFCREAL"&&expected!=="IFCPOSITIVELENGTHMEASURE"&&expected!=="IFCCOUNTMEASURE"&&expected!=="IFCLENGTHMEASURE"&&expected!=="IFCAREAMEASURE"&&expected!=="IFCVOLUMEMEASURE"&&expected!=="IFCPLANEANGLEMEASURE"&&expected!=="IFCTHERMODYNAMICTEMPERATUREMEASURE"&&expected!=="IFCMASSMEASURE"&&expected!=="IFCNORMALISEDRATIOMEASURE"&&expected!=="IFCIDENTIFIER"&&expected!=="IFCQUANTITYLENGTH"&&expected!=="IFCQUANTITYAREA"&&expected!=="IFCQUANTITYVOLUME")throw Error("ifc.scalar.input");worker.postMessage(await editor.owner.checkPrivateScalar(revision,{product,set,relation,property},requestId,expected,progress));} else if (data.kind === "property-eligibility") {
      const {revision,requestId,product,set,relation,property}=data;if(typeof requestId!=="string"||!requestId||requestId.length>128)throw Error("ifc.label.input");
      const result=await editor.owner.checkPrivateLabel(revision,{product,set,relation,property},requestId,progress);worker.postMessage(result);
    } else if (data.kind === "occurrence-material-inspection") {
      if(!editor.owner.inspectOccurrenceMaterial||typeof data.requestId!=="string"||!data.requestId||data.requestId.length>128)throw Error("ifc.occurrence-material.input");const control={signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress};worker.postMessage(await editor.owner.inspectOccurrenceMaterial(data.revision,data.occurrence,data.requestId,control));
    } else if (data.kind === "inherited-material-inspection") {
      if(!editor.owner.inspectInheritedTypeMaterial||typeof data.requestId!=="string"||!data.requestId||data.requestId.length>128)throw Error("ifc.inherited-material.input");const control={signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress};worker.postMessage(await editor.owner.inspectInheritedTypeMaterial(data.revision,data.occurrence,data.requestId,control));
    } else if (data.kind === "type-layer-inspection") {
      if(!editor.owner.inspectTypeLayerDisplay||typeof data.requestId!=="string"||!data.requestId||data.requestId.length>128)throw Error("ifc.type-layer.input");const control={signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress};worker.postMessage(await editor.owner.inspectTypeLayerDisplay(data.revision,data.type,data.requestId,control));
    } else if (data.kind === "type-material-display") {
      if(!editor.owner.inspectTypeMaterialDisplay||typeof data.requestId!=="string"||!data.requestId||data.requestId.length>128)throw Error("ifc.type-material.input");const control={signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress};worker.postMessage(await editor.owner.inspectTypeMaterialDisplay(data.revision,data.type,data.requestId,control));
    } else if (data.kind === "type-material-inspection") {
      if(!editor.owner.inspectPrivateTypeMaterial||typeof data.requestId!=="string"||!data.requestId||data.requestId.length>128)throw Error("ifc.type-material.input");const control={signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress};worker.postMessage(await editor.owner.inspectPrivateTypeMaterial(data.revision,data.type,data.requestId,control));
    } else if (data.kind === "layer2-inspection") {
      if(!editor.owner.inspectLayerUsage||typeof data.requestId!=="string"||!data.requestId||data.requestId.length>128)throw Error("ifc.layer2.input");worker.postMessage(await editor.owner.inspectLayerUsage(data.revision,data.product,data.requestId,progress));
    } else if (data.kind === "material-inspection") {
      if(!editor.owner.inspectPrivateMaterial||typeof data.requestId!=="string"||!data.requestId||data.requestId.length>128)throw Error("ifc.material.input");worker.postMessage(await editor.owner.inspectPrivateMaterial(data.revision,data.product,data.requestId,progress));
    } else if (data.kind === "properties") {
      const result=await editor.owner.readProperties(data.revision,data.product,data.requestId,(work,limit)=>progress("edition-properties",work,limit));
      worker.postMessage(result);
    } else if ((data as any).kind === "held-label-hold" || (data as any).kind === "held-label-recheck" || (data as any).kind === "held-label-apply" || (data as any).kind === "held-label-release") {
      const row=data as any,kind=row.kind,owner=editor.owner as any;
      const fields=kind==="held-label-hold"?["kind","revision","requestId","product","relation","set","property"]:kind==="held-label-apply"?["kind","revision","requestId","token","value"]:["kind","revision","requestId","token"];
      if(editorEdition!=="IFC2X3"||Object.keys(row).sort().join()!==fields.sort().join()||typeof row.requestId!=="string"||!/^[a-zA-Z0-9._-]{1,128}$/.test(row.requestId))throw Error("ifc.label.held-input");
      const control={signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress};
      if(kind==="held-label-hold"){
        const address={product:row.product,relation:row.relation,set:row.set,property:row.property},ids=Object.values(address);
        if(!ids.every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)||new Set(ids).size!==4||!owner.holdPrivateLabelV1)throw Error("ifc.label.held-input");
        const token=await owner.holdPrivateLabelV1(row.revision,address,control);
        worker.postMessage({kind:"held-label-held",requestId:row.requestId,revision:row.revision,token,...address} as any);
      }else{
        if(typeof row.token!=="string"||!/^[0-9a-f-]{36}$/.test(row.token))throw Error("ifc.label.held-input");
        if(kind==="held-label-recheck"){
          const proof=await owner.recheckHeldPrivateLabelV1(row.revision,row.token,control);
          worker.postMessage({kind:"held-label-checked",requestId:row.requestId,...proof} as any);
        }else if(kind==="held-label-release"){
          owner.releasePrivateLabelV1(row.token);worker.postMessage({kind:"held-label-released",requestId:row.requestId,revision:row.revision} as any);
        }else{
          if(typeof row.value!=="string"||row.value.length>IFC_LABEL_MAX_CODE_UNITS||!row.value.isWellFormed())throw Error("ifc.label.input");
          validateLabelPayload({value:row.value},"IFC2X3");
          const encoded=writeIfcStepValue({kind:"string",value:row.value});if(new TextEncoder().encode(encoded.slice(1,-1)).byteLength>32767)throw Error("ifc.label.exchange-length");
          const applied=await owner.applyHeldPrivateLabelV1(row.revision,row.token,row.value,control);
          editor.record(applied);
          worker.postMessage({kind:"held-label-edited",requestId:row.requestId,change:applied,state:state(editor.owner)} as any);
        }
      }
    } else if (data.kind === "edit") {
      const applied = await change(editor, data.revision, data.edit);
      editor.record(applied);
      worker.postMessage({ kind: "edited", change: applied, state: state(editor.owner) });
    } else if (data.kind === "spatial") {
      const index = editor.spatial();
      worker.postMessage({ kind: "spatial", index });
    } else if(data.kind==="export"){
      const file = await editor.export();
      worker.postMessage({ kind: "exported", file });
    }else throw Error("ifc.worker.command");
  }
  catch (failure) { worker.postMessage({ kind: "error", message: failure instanceof Error ? failure.message : String(failure), ...(failure instanceof IfcUtf8Error ? {encoding:true} : {}) }); }
  finally { busy = false; }
};
