import {IfcLivenessDeadline,IfcWorkerLivenessError,ifcLivenessClock} from "./ifc-worker-liveness.ts";
import {createLabelSessionV1} from "./held-label-session.ts";
import {readColumnDepthLexeme} from "../../../../../🔎️details/✏️edit/column-depth-lexeme.ts";
import {readDepthLengthUnit,type DepthLengthUnit} from "../../../../../🔎️details/✏️edit/depth-length-unit.ts";
import type {GeometryScene} from "../../../../../📐️geometry/🟦️.ts";
import {IFC4_LABEL_MAX_CODE_UNITS,IFC_LABEL_MAX_CODE_UNITS,validateLabelPayload,validatePrivateScalar,type PrivateScalarValue} from "../../../../../🔎️details/✏️edit/private_label.ts";
import {EarlierPropertySessionGate} from "./earlier-property-gate.ts";
import type {PropertyQueryResult} from "../../../../../🔎️details/✏️edit/earlier_property_query.ts";
import { readPart21Header, writePart21, type Part21Value } from "../../../../../../../📇️registry/🧬️contract/📐️part21/🟦️.ts";
import type { IfcExchangeDiagnostic, IfcExchangeOutcome, IfcTriangleMesh } from "../🚪️io/geometry.ts";
import type { IfcSnapshot } from "../🧬️schema/📸️snapshot/🟦️.ts";
import { IfcStepError, IfcUtf8Error, type IfcIoControl } from "../🚪️io/control.ts";
import type { SpatialIndex } from "./spatial-index.ts";

function ifcWorkerUrl():URL {
  const version=typeof document==="undefined"?undefined:document.documentElement.dataset.ifcWorkerVersion;
  if(!version||!/^[a-f0-9]{16}$/u.test(version))throw new IfcWorkerUnavailableError("IFC worker version is unavailable");
  const url=new URL("./edition-worker.js",import.meta.url);
  url.searchParams.set("v",version);
  return url;
}

export type EarlierIfcEdition = "IFC4" | "IFC2X3";
export type IfcEdition = EarlierIfcEdition | "IFC4X3_ADD2";
export type EditionEntity = { id: bigint; globalId?: string; typeName: string; materialType?: boolean; materialOccurrence?: boolean; name: string | undefined; editable: boolean; optional: boolean; description?: string; descriptionEditable: boolean; descriptionOptional: boolean; columnDepthSimple?: boolean; objectType?: string; objectTypeEditable: boolean; tag?: string; tagEditable: boolean; longName?: string; longNameEditable: boolean };
export type EditionLayerUsage={id:bigint;set:bigint;setName?:string;direction:"AXIS1"|"AXIS2"|"AXIS3";sense:"POSITIVE"|"NEGATIVE";offset:string;offsetPrecision?:"source"|"binary64";extent?:string;extentPrecision?:"source"|"binary64";unit:string;layers:{id:bigint;material:bigint;name:string;layerName?:string;thickness:string;precision?:"source"|"binary64"}[]};
function materialDecimal(value:unknown,precision:unknown,domain:"signed"|"nonnegative"|"positive"):boolean{
 if(typeof value!=="string"||value.length>4096||!Number.isFinite(Number(value)))return false;
 if(precision==="source"){
  if(!/^[+-]?[0-9]+[.][0-9]*(?:[Ee][+-]?[0-9]+)?$/.test(value))return false;
  const mantissa=value.split(/[Ee]/)[0]!,negative=mantissa.startsWith("-"),zero=!/[1-9]/.test(mantissa);
  return domain==="signed"||domain==="nonnegative"&&(!negative||zero)||domain==="positive"&&!negative&&!zero;
 }
 if(precision!==undefined&&precision!=="binary64"||value.length>32)return false;
 const n=Number(value);if(value!==String(n)&&!(value==="-0"&&Object.is(n,-0)))return false;
 return domain==="signed"||domain==="nonnegative"&&n>=0&&!Object.is(n,-0)||domain==="positive"&&n>0;
}
function validLayerUsage(value:unknown,material:bigint):value is EditionLayerUsage{
 if(!value||typeof value!=="object")return false;const v=value as EditionLayerUsage,id=(x:unknown)=>typeof x==="bigint"&&x>0n&&x<=18446744073709551615n,text=(x:unknown)=>typeof x==="string"&&x.length<=32767,number=(x:unknown)=>typeof x==="string"&&x.length<=32&&/^-?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:e[+-]?[0-9]+)?$/iu.test(x)&&Number.isFinite(Number(x));
 if(v.id!==material||!id(v.id)||!id(v.set)||(v.setName!==undefined&&!text(v.setName))||!["AXIS1","AXIS2","AXIS3"].includes(v.direction)||!["POSITIVE","NEGATIVE"].includes(v.sense)||!materialDecimal(v.offset,v.offsetPrecision,"signed")||(v.extent===undefined?v.extentPrecision!==undefined:!materialDecimal(v.extent,v.extentPrecision,"positive"))||!["unresolved","am","fm","pm","nm","µm","mm","cm","dm","m","dam","hm","km","Mm","Gm","Tm","Pm","Em"].includes(v.unit)||!Array.isArray(v.layers)||v.layers.length<1||v.layers.length>256)return false;
 return v.layers.every(layer=>!!layer&&typeof layer==="object"&&id(layer.id)&&id(layer.material)&&text(layer.name)&&(layer.layerName===undefined||text(layer.layerName))&&materialDecimal(layer.thickness,layer.precision,"nonnegative"));
}
function validLayer2(value:unknown):value is EditionLayerUsage{
 if(!value||typeof value!=="object")return false;const v=value as EditionLayerUsage,id=(x:unknown)=>typeof x==="bigint"&&x>0n&&x<=18446744073709551615n,text=(x:unknown)=>typeof x==="string"&&x.length<=32767,decimal=(x:unknown,positive=false)=>{if(typeof x!=="string"||x.length>4115||!/^[-]?[0-9]+(?:[.][0-9]+)?(?:e[-]?[0-9]+)?$/iu.test(x))return false;const mantissa=x.split(/[eE]/)[0]!;return !positive||!mantissa.startsWith("-")&&/[1-9]/.test(mantissa)};
 if(!id(v.id)||!id(v.set)||(v.setName!==undefined&&!text(v.setName))||!["AXIS1","AXIS2","AXIS3"].includes(v.direction)||!["POSITIVE","NEGATIVE"].includes(v.sense)||!decimal(v.offset)||v.extent!==undefined||!["unresolved","am","fm","pm","nm","µm","mm","cm","dm","m","dam","hm","km","Mm","Gm","Tm","Pm","Em"].includes(v.unit)||!Array.isArray(v.layers)||v.layers.length<1||v.layers.length>256)return false;
 return v.layers.every(layer=>!!layer&&typeof layer==="object"&&id(layer.id)&&id(layer.material)&&text(layer.name)&&layer.layerName===undefined&&decimal(layer.thickness,true));
}
type EditionLayerSet={id:bigint;setName?:string;unit:string;layers:EditionLayerUsage["layers"]};
function validTypeLayerSet(value:unknown):value is EditionLayerSet{
 if(!value||typeof value!=="object")return false;const v=value as EditionLayerSet,id=(x:unknown)=>typeof x==="bigint"&&x>0n&&x<=18446744073709551615n,text=(x:unknown)=>typeof x==="string"&&x.length<=32767,number=(x:unknown)=>typeof x==="string"&&x.length<=32&&/^-?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:e[+-]?[0-9]+)?$/iu.test(x)&&Number.isFinite(Number(x));
 if(!id(v.id)||(v.setName!==undefined&&!text(v.setName))||!["unresolved","am","fm","pm","nm","µm","mm","cm","dm","m","dam","hm","km","Mm","Gm","Tm","Pm","Em"].includes(v.unit)||!Array.isArray(v.layers)||v.layers.length<1||v.layers.length>256)return false;
 return v.layers.every(layer=>!!layer&&typeof layer==="object"&&id(layer.id)&&id(layer.material)&&text(layer.name)&&(layer.layerName===undefined||text(layer.layerName))&&materialDecimal(layer.thickness,layer.precision,"nonnegative"));
}
export type EditionPreview = { entities: EditionEntity[]; meshes: IfcTriangleMesh[]; findings: IfcExchangeDiagnostic[]; limited: boolean; fileName?: string; metresPerUnit?: number; declaredSiLength?: Extract<DepthLengthUnit,{kind:"si"}> };
export type EditionEdit = {kind:"setWallDepth";product:bigint;value:string} | {kind:"setColumnDepth";product:bigint;value:string} | {kind:"replaceOccurrenceMaterial";product:bigint;relation:bigint;original:bigint;replacement:bigint} | {kind:"setPrivateTypeMaterial";type:bigint;relation:bigint;material:bigint;value:string} | {kind:"setPrivateMaterial";product:bigint;relation:bigint;material:bigint;value:string} | {kind:"setPrivateTypeLabel";type:bigint;set:bigint;property:bigint;value:string} | {kind:"forkIdentifier";product:bigint;relation:bigint;set:bigint;property:bigint;value:string} | {kind:"setPrivateScalar";product:bigint;set:bigint;relation:bigint;property:bigint;value:PrivateScalarValue} | {kind:"setPrivateLabel";product:bigint;set:bigint;relation:bigint;property:bigint;value:string} | { kind: "set"; id: bigint; value: string | null } | { kind: "setDescription"; id: bigint; value: string | null } | { kind: "setObjectType"; id: bigint; value: string | null } | { kind: "setTag"; id: bigint; value: string | null } | { kind: "setLongName"; id: bigint; value: string | null } | { kind: "setFileName"; value: string } | { kind: "undo" } | { kind: "redo" };
export type EditionEditState = { revision: string; canUndo: boolean; canRedo: boolean };
export type ForkChange={kind:"fork-property";product:bigint;relation:bigint;set:bigint;property:bigint;newProperty?:bigint;membersBefore:readonly bigint[];direction:"set"|"undo"|"redo";before:string;after:string;unchanged?:true};
export type EditionChange = {kind:"wall-depth";id:bigint;product:bigint;representation:bigint;value:string;sourceOriginal:string;scene:GeometryScene;unchanged?:true} | {kind:"column-depth";id:bigint;product:bigint;representation:bigint;value:string;sourceOriginal:string;scene:GeometryScene;unchanged?:true} | {kind:"material-replacement";id:bigint;product:bigint;relation:bigint;original:bigint;replacement:bigint;sourceOriginal:bigint;value:bigint} | {kind:"type-material";id:bigint;type:bigint;relation:bigint;material:bigint;slot:number;value:string;unchanged?:true} | {kind:"material-name";id:bigint;product:bigint;relation:bigint;material:bigint;value:string;unchanged?:true} | {kind:"type-property";id:bigint;type:bigint;set:bigint;property:bigint;slot:number;value:string;unchanged?:true} | ForkChange | {kind:"property-scalar";id:bigint;product:bigint;set:bigint;relation:bigint;property:bigint;slot:number;value:PrivateScalarValue;unchanged?:true} | {kind:"property";id:bigint;product:bigint;set:bigint;relation:bigint;property:bigint;slot:number;value:string;unchanged?:true} | { id: bigint; value: string | null; field?: "description" | "objectType" | "tag" | "longName" } | { kind: "header"; field: "fileName"; value: string };
type HeldLabelTarget=Readonly<{product:bigint;relation:bigint;set:bigint;property:bigint}>;
export type EditionRequest =
  | ({kind:"held-label-hold";revision:string;requestId:string}&HeldLabelTarget)
  | {kind:"held-label-recheck"|"held-label-release";revision:string;requestId:string;token:string}
  | {kind:"held-label-apply";revision:string;requestId:string;token:string;value:string}

  | {kind:"column-depth-inspection";revision:string;product:bigint;requestId:string}
  | {kind:"prepare-column-depth-history";revision:string;direction:"undo"|"redo"}
  | {kind:"prepare-column-depth";revision:string;product:bigint;value:string}
  | {kind:"commit-column-depth";revision:string;token:string}
  | {kind:"wall-depth-inspection";revision:string;product:bigint;requestId:string}
  | {kind:"prepare-wall-depth-history";revision:string;direction:"undo"|"redo"}
  | {kind:"prepare-wall-depth";revision:string;product:bigint;value:string}
  | {kind:"commit-wall-depth";revision:string;token:string}
  | {kind:"selected-source";edition:EarlierIfcEdition;source:Blob;product:bigint;revision:string;requestId:string;replay?:EditionEdit[]}
  | { kind: "detect-ready" }
  | { kind: "ifc4x3-preview"; source: string; sourceIdentity?:true }
  | { kind: "ifc4x3-ack"; sequence: number }
  | { kind: "detect"; source: Blob }
  | { kind: "open"; edition: EarlierIfcEdition; source: Blob; preview: boolean; replay: EditionEdit[] }
  | { kind: "edit"; revision: string; edit: EditionEdit }
  | { kind: "export"; revision: string }
  | { kind: "spatial"; revision: string }
  | {kind:"occurrence-material-inspection";revision:string;occurrence:bigint;requestId:string}
  | {kind:"inherited-material-inspection";revision:string;occurrence:bigint;requestId:string}
  | {kind:"type-layer-inspection";revision:string;type:bigint;requestId:string}
  | {kind:"type-material-display";revision:string;type:bigint;requestId:string}
  | {kind:"type-material-inspection";revision:string;type:bigint;requestId:string}
  | {kind:"layer2-inspection";revision:string;product:bigint;requestId:string}
  | {kind:"material-inspection";revision:string;product:bigint;requestId:string}
  | {kind:"properties";revision:string;product:bigint;requestId:string}
  | {kind:"type-property-eligibility";revision:string;requestId:string;type:bigint;set:bigint;property:bigint}
  | {kind:"property-eligibility";revision:string;requestId:string;product:bigint;set:bigint;relation:bigint;property:bigint}
  | {kind:"property-scalar-eligibility";revision:string;requestId:string;product:bigint;set:bigint;relation:bigint;property:bigint;expected:"IFCBOOLEAN"|"IFCLOGICAL"|"IFCINTEGER"|"IFCTEXT"|"IFCREAL"|"IFCPOSITIVELENGTHMEASURE"|"IFCCOUNTMEASURE"|"IFCLENGTHMEASURE"|"IFCAREAMEASURE"|"IFCVOLUMEMEASURE"|"IFCPLANEANGLEMEASURE"|"IFCTHERMODYNAMICTEMPERATUREMEASURE"|"IFCMASSMEASURE"|"IFCNORMALISEDRATIOMEASURE"|"IFCIDENTIFIER"|"IFCQUANTITYLENGTH"|"IFCQUANTITYAREA"|"IFCQUANTITYVOLUME"};
export type EditionMessage =
  | ({kind:"held-label-held";revision:string;requestId:string;token:string}&HeldLabelTarget)
  | ({kind:"held-label-checked";revision:string;requestId:string;raw:string;type:"IFCLABEL";unit:"absent";value:string}&HeldLabelTarget)
  | {kind:"held-label-released";revision:string;requestId:string}
  | {kind:"held-label-edited";requestId:string;change:Extract<EditionChange,{kind:"property"}>;state:EditionEditState}

  | {kind:"column-depth-inspection";revision:string;product:bigint;requestId:string;solid:bigint;representation:bigint;value:string;unit:DepthLengthUnit;editScope:"depth"|"quantities"|"read-only"}
  | {kind:"column-depth-history-prepared";revision:string;nonDepth:true}
  | {kind:"column-depth-prepared";revision:string;product:bigint;representation:bigint;scene:GeometryScene;unchanged:true}
  | {kind:"column-depth-prepared";revision:string;product:bigint;solid:bigint;representation:bigint;sourceOriginal:string;scene:GeometryScene;token:string}
  | {kind:"wall-depth-inspection";revision:string;product:bigint;requestId:string;solid:bigint;representation:bigint;value:string;unit:DepthLengthUnit}
  | {kind:"wall-depth-history-prepared";revision:string;nonDepth:true}
  | {kind:"wall-depth-prepared";revision:string;product:bigint;representation:bigint;scene:GeometryScene;unchanged:true}
  | {kind:"wall-depth-prepared";revision:string;product:bigint;solid:bigint;representation:bigint;sourceOriginal:string;scene:GeometryScene;token:string}
  | {kind:"selected-source";product:bigint;revision:string;requestId:string;preview:EditionPreview}
  | { kind: "detect-ready" }
  | { kind: "ifc4x3-preview"; snapshot: IfcSnapshot; geometry: IfcExchangeOutcome<IfcTriangleMesh[]>; sourceIdentity?:string }
  | {kind:"ifc4x3-header";header:IfcSnapshot["header"];count:number;batches:number}
  | {kind:"ifc4x3-batch";sequence:number;start:number;entities:IfcSnapshot["entities"]}
  | {kind:"ifc4x3-complete";geometry:IfcExchangeOutcome<IfcTriangleMesh[]>;sourceIdentity?:string}
  | { kind: "ifc4x3-error"; message: string; code?: string; offset?: number }
  | { kind: "detected"; edition: IfcEdition }
  | { kind: "detect-error"; reason: IfcEditionDetectReason; detail: string }
  | { kind: "progress"; phase: string; completed: number; total: number }
  | { kind: "opened"; preview?: EditionPreview; state: EditionEditState }
  | { kind: "edited"; change: EditionChange; state: EditionEditState }
  | { kind: "exported"; file: Blob }
  | { kind: "spatial"; index: SpatialIndex }
  | {kind:"occurrence-material";revision:string;requestId:string;scope:"occurrence";occurrence:bigint;relation:bigint;material:bigint;value:string;affected:number;layerUsage?:EditionLayerUsage;replacementChoices?:{id:bigint;name:string}[];replacementChoicesTruncated?:boolean}
  | {kind:"occurrence-material";revision:string;requestId:string;scope:"type";occurrence:bigint;type:bigint;typeRelation:bigint;relation:bigint;material:bigint;value:string;occurrences:number;editable:boolean}
  | {kind:"inherited-material";revision:string;requestId:string;occurrence:bigint;type:bigint;typeRelation:bigint;relation:bigint;material:bigint;value:string;occurrences:number;editable:boolean}
  | {kind:"type-layer-display";revision:string;requestId:string;type:bigint;relation:bigint;occurrences:number;set:EditionLayerSet}
  | {kind:"type-material-display";revision:string;requestId:string;type:bigint;relation:bigint;material:bigint;value:string;occurrences:number;editable:boolean}
  | {kind:"type-material-eligibility";revision:string;requestId:string;type:bigint;relation:bigint;material:bigint;value:string;occurrences:number;eligible:true}
  | {kind:"layer-usage";revision:string;requestId:string;product:bigint;relation:bigint;affected:number;usage:EditionLayerUsage}
  | {kind:"material-eligibility";revision:string;requestId:string;product:bigint;relation:bigint;material:bigint;value:string;eligible:true;renameEligible?:boolean;replacementChoices?:{id:bigint;name:string}[];replacementChoicesTruncated?:boolean}
  | PropertyQueryResult
  | {kind:"type-property-eligibility";revision:string;requestId:string;type:bigint;set:bigint;property:bigint;value:string;occurrences:number;eligible:true}
  | {kind:"property-eligibility";revision:string;requestId:string;product:bigint;set:bigint;relation:bigint;property:bigint;value:string;eligible:true}
  | {kind:"property-scalar-eligibility";revision:string;requestId:string;product:bigint;set:bigint;relation:bigint;property:bigint;value:PrivateScalarValue;eligible:true}
  | { kind: "error"; message: string; encoding?: boolean };
type EditionResponse = Exclude<EditionMessage, { kind: "progress" | "error" }>;

/** 📮 A worker returned data that could not satisfy the active request. */
export class IfcEditionResponseError extends Error{
  constructor(){super("Invalid IFC edition worker response");this.name="IfcEditionResponseError"}
}

type EditionSessionRequest=Exclude<EditionRequest,{kind:"detect-ready"|"detect"|"ifc4x3-preview"|"ifc4x3-ack"|"selected-source"}>;

const editionSessionReplies={
  "wall-depth-inspection":["wall-depth-inspection"],
  "prepare-wall-depth-history":["wall-depth-history-prepared","wall-depth-prepared"],
  "prepare-wall-depth":["wall-depth-prepared"],
  "commit-wall-depth":["edited"],
  "column-depth-inspection":["column-depth-inspection"],
  "prepare-column-depth-history":["column-depth-history-prepared","column-depth-prepared"],
  "prepare-column-depth":["column-depth-prepared"],
  "commit-column-depth":["edited"],
  open:["opened"],
  edit:["edited"],
  export:["exported"],
  spatial:["spatial"],
  "occurrence-material-inspection":["occurrence-material"],
  "inherited-material-inspection":["inherited-material"],
  "type-layer-inspection":["type-layer-display"],
  "type-material-display":["type-material-display"],
  "type-material-inspection":["type-material-eligibility"],
  "layer2-inspection":["layer-usage"],
  "material-inspection":["material-eligibility"],
  properties:["properties"],
  "type-property-eligibility":["type-property-eligibility"],
  "held-label-hold":["held-label-held"],
  "held-label-recheck":["held-label-checked"],
  "held-label-apply":["held-label-edited"],
  "held-label-release":["held-label-released"],
  "property-eligibility":["property-eligibility"],
  "property-scalar-eligibility":["property-scalar-eligibility"],
} as const satisfies Record<EditionSessionRequest["kind"],readonly EditionResponse["kind"][]>;

const editionRecord=(value:unknown):value is Record<string,unknown>=>!!value&&typeof value==="object"&&!Array.isArray(value);
const editionProgress=(value:Extract<EditionMessage,{kind:"progress"}>)=>
  typeof value.phase==="string"&&Number.isFinite(value.completed)&&value.completed>=0&&Number.isFinite(value.total)&&value.total>=0;
const editionState=(value:unknown):value is EditionEditState=>
  editionRecord(value)&&typeof value.revision==="string"&&value.revision.length>0&&typeof value.canUndo==="boolean"&&typeof value.canRedo==="boolean";
const editionPreview=(value:unknown,allowDeclaredSiLength=false):value is EditionPreview=>{
  if(!editionRecord(value)||!Array.isArray(value.entities)||!Array.isArray(value.meshes)||!Array.isArray(value.findings)||typeof value.limited!=="boolean")return false;
  const scale=value.metresPerUnit;
  if(scale!==undefined&&(typeof scale!=="number"||!Number.isFinite(scale)||scale<=0))return false;
  if(value.declaredSiLength===undefined)return true;
  const unit=readDepthLengthUnit(value.declaredSiLength);
  return allowDeclaredSiLength&&unit?.kind==="si"&&10**unit.scale10===scale;
};

function validEditionReply(request:EditionSessionRequest,data:EditionResponse):boolean{
  const kinds:readonly string[]=editionSessionReplies[request.kind];
  if(!kinds.includes(data.kind))return false;
  switch(data.kind){
    case "held-label-held":return request.kind==="held-label-hold"&&data.requestId===request.requestId&&data.revision===request.revision&&data.product===request.product&&data.relation===request.relation&&data.set===request.set&&data.property===request.property&&typeof data.token==="string";
    case "held-label-checked":return request.kind==="held-label-recheck"&&data.requestId===request.requestId&&data.revision===request.revision&&data.type==="IFCLABEL"&&data.unit==="absent"&&typeof data.raw==="string"&&typeof data.value==="string";
    case "held-label-released":return request.kind==="held-label-release"&&data.requestId===request.requestId&&data.revision===request.revision;
    case "held-label-edited":return request.kind==="held-label-apply"&&data.requestId===request.requestId&&editionState(data.state)&&editionRecord(data.change)&&data.change.kind==="property";
    case "opened":return editionState(data.state)&&(data.preview===undefined?request.kind!=="open"||!request.preview:editionPreview(data.preview,request.kind==="open"&&request.edition==="IFC4"));
    case "edited":return editionState(data.state)&&editionRecord(data.change)&&(
      ("kind" in data.change&&data.change.kind==="header")||
      ("kind" in data.change&&data.change.kind==="fork-property")||
      ("id" in data.change&&typeof data.change.id==="bigint")
    );
    case "exported":return data.file instanceof Blob;
    case "wall-depth-prepared":
    case "column-depth-prepared":return editionRecord(data.scene)&&Array.isArray(data.scene.meshes);
    default:return true;
  }
}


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
  readonly #operations=new EarlierPropertySessionGate(256);
  #generation = 0;

 #heldEpoch:object={};
 #heldControl:IfcIoControl|undefined;
 #heldBridge=createLabelSessionV1({
  generation:()=>this.#heldEpoch,
  invoke:(request,signal)=>this.#request(request as EditionSessionRequest,{...this.#heldControl,signal}),
  record:(command,state)=>{this.#edits.push(command as EditionEdit);this.#state=state as EditionEditState},
  retire:()=>this.#closeWorker(),
 });
 #heldOperation<T>(control:IfcIoControl,resume:boolean,task:(signal:AbortSignal)=>Promise<T>):Promise<T>{
  return this.#ordered(control,async owned=>{
   if(this.#edition!=="IFC2X3")throw Error("ifc.label.edition");
   if(resume)await this.#resume(owned);else if(!this.#worker||!this.#state)throw Error("ifc.label.session-retired");
   this.#heldControl=owned;
   try{return await task(owned.signal??new AbortController().signal)}finally{this.#heldControl=undefined}
  });
 }
 holdPrivateLabelDraftV1(revision:string,target:HeldLabelTarget,control:IfcIoControl){
  const captured={...target};return this.#heldOperation(control,true,signal=>{if(this.#state!.revision!==revision)throw Error("ifc.label.stale");return this.#heldBridge.hold(revision,captured,signal)});
 }
 recheckPrivateLabelDraftV1(handle:object,revision:string,control:IfcIoControl){
  return this.#heldOperation(control,false,signal=>{if(this.#state!.revision!==revision)throw Error("ifc.label.stale");return this.#heldBridge.recheck(handle,revision,signal)});
 }
 applyPrivateLabelDraftV1(handle:object,revision:string,value:string,control:IfcIoControl){
  return this.#heldOperation(control,false,signal=>{if(this.#state!.revision!==revision)throw Error("ifc.label.stale");if(this.#edits.length>=16384)throw Error("IFC edit history limit reached");return this.#heldBridge.apply(handle,revision,value,signal)});
 }
 discardPrivateLabelDraftV1(handle:object,control:IfcIoControl){
  return this.#heldOperation(control,false,signal=>this.#heldBridge.release(handle,this.#state!.revision,signal));
 }

  readonly #companions = new Set<()=>void>();
  #pending: { worker: Worker; fail: (failure: unknown) => void } | undefined;

  constructor(edition: EarlierIfcEdition, original: Blob, replay: readonly EditionEdit[] = []) {
    this.#edition = edition;
    this.#original = original;
    this.#edits.push(...replay.map(edit => edit.kind === "setPrivateScalar" ? {...edit,value:validatePrivateScalar(edit.value)} : ({...edit})));
  }

  get revision():string|undefined{return this.#state?.revision}
  get canSelectedPreview():boolean {return !!this.#state;}
  get canUndo(): boolean { return this.#state?.canUndo ?? false; }
  get canRedo(): boolean { return this.#state?.canRedo ?? false; }

  draftCommands(): EditionEdit[] { return this.#edits.map(edit => edit.kind === "setPrivateScalar" ? {...edit,value:validatePrivateScalar(edit.value)} : ({...edit})); }

  close(): void { this.#operations.cancelAll(); for(const cancel of this.#companions)cancel();this.#closeWorker(); }

  #closeWorker(): void {
    const worker = this.#worker;
    this.#worker = undefined;
    this.#generation++;
    this.#heldEpoch={};this.#heldBridge.invalidate();
    if (worker) worker.terminate();
    if (worker && this.#pending?.worker === worker) this.#pending.fail(new Error("IFC edition session closed"));
  }

  /** 🎯 Project one occurrence from the acknowledged IFC revision in a separate worker. */
  selectedPreview(product:bigint,requestId:string,control:IfcIoControl):Promise<EditionPreview>{
    if(typeof product!=="bigint"||product<=0n||product>18446744073709551615n||typeof requestId!=="string"||!requestId||requestId.length>128||!this.#state) return Promise.reject(Error("ifc.selected.unavailable"));
    const revision=this.#state.revision,generation=this.#generation,editCount=this.#edits.length;
    const replay=this.#state.canUndo?this.draftCommands():undefined;
    const worker=new Worker(ifcWorkerUrl(),{type:"module"});
    return new Promise((resolve,reject)=>{
      let settled=false;const finish=(error?:unknown,preview?:EditionPreview)=>{if(settled)return;settled=true;control.signal?.removeEventListener("abort",cancel);this.#companions.delete(cancel);worker.terminate();if(error!==undefined)reject(error);else resolve(preview!)};
      const cancel=()=>finish(control.signal?.reason??Error("ifc.selected.cancelled"));
      this.#companions.add(cancel);if(control.signal?.aborted){cancel();return}control.signal?.addEventListener("abort",cancel,{once:true});
      worker.onmessage=({data}:MessageEvent<EditionMessage>)=>{
        if(!editionRecord(data)){finish(new IfcEditionResponseError());return}
        if(data.kind==="progress"){
          if(!editionProgress(data)){finish(new IfcEditionResponseError());return}
          try{control.progress?.(data)}catch(error){finish(error)}
          return;
        }
        if(data.kind==="error"){finish(typeof data.message==="string"?Error(data.message):new IfcEditionResponseError());return}
        if(data.kind!=="selected-source"||data.product!==product||data.revision!==revision||data.requestId!==requestId||this.#generation!==generation||this.#state?.revision!==revision||this.#edits.length!==editCount){
          finish(Error("ifc.selected.stale"));return;
        }
        if(!editionPreview(data.preview)){finish(new IfcEditionResponseError());return}
        finish(undefined,data.preview);
      };
      worker.onerror=event=>finish(Error(event.message||"ifc.selected.worker"));worker.onmessageerror=()=>finish(Error("ifc.selected.worker"));
      try{worker.postMessage({kind:"selected-source",edition:this.#edition,source:this.#original,product,revision,requestId,replay} satisfies EditionRequest)}catch(error){finish(error)}
    });
  }
  open(control: IfcIoControl): Promise<EditionPreview> { return this.#ordered(control,c=>this.#open(c)); }
  async #open(control: IfcIoControl): Promise<EditionPreview> {
    const response = await this.#connect(true, control);
    if (!response.preview) throw new Error("Missing IFC preview");
    return response.preview;
  }

  inspectColumnDepthAtRevision(revision:string,product:bigint,requestId:string,control:IfcIoControl){if(this.#edition!=="IFC4"||!revision||typeof product!=="bigint"||product<1n||product>18446744073709551615n||typeof requestId!=="string"||!requestId||requestId.length>128)return Promise.reject(Error("ifc.depth.input"));return this.#ordered(control,async owned=>{if(this.#state?.revision!==revision)throw Error("ifc.depth.stale");await this.#resume(owned);const workerRevision=this.#state!.revision,response=await this.#request({kind:"column-depth-inspection",revision:workerRevision,product,requestId},owned);owned.signal?.throwIfAborted();if(this.#state!.revision!==workerRevision||response.kind!=="column-depth-inspection"||response.revision!==workerRevision||response.product!==product||response.requestId!==requestId||![response.solid,response.representation].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)||typeof response.value!=="string"||response.value.length>4096||!/^[+]?(?:[0-9]+[.][0-9]*|[.][0-9]+)(?:[Ee][+-]?[0-9]+)?$/.test(response.value)||!Number.isFinite(Number(response.value))||Number(response.value)<=0)throw Error("ifc.depth.stale");const unit=readDepthLengthUnit(response.unit);if(!unit)throw Error("ifc.depth.unit");if(response.editScope!=="depth"&&response.editScope!=="quantities"&&response.editScope!=="read-only")throw Error("ifc.depth.scope");return {...response,unit}})}
  inspectWallDepthAtRevision(revision:string,product:bigint,requestId:string,control:IfcIoControl){if((this.#edition!=="IFC2X3"&&this.#edition!=="IFC4")||!revision||typeof product!=="bigint"||product<1n||product>18446744073709551615n||typeof requestId!=="string"||!requestId||requestId.length>128)return Promise.reject(Error("ifc.depth.input"));return this.#ordered(control,async owned=>{if(this.#state?.revision!==revision)throw Error("ifc.depth.stale");await this.#resume(owned);const workerRevision=this.#state!.revision,response=await this.#request({kind:"wall-depth-inspection",revision:workerRevision,product,requestId},owned);owned.signal?.throwIfAborted();if(this.#state!.revision!==workerRevision||response.kind!=="wall-depth-inspection"||response.revision!==workerRevision||response.product!==product||response.requestId!==requestId||![response.solid,response.representation].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)||typeof response.value!=="string"||response.value.length>4096||!/^[+]?(?:[0-9]+[.][0-9]*|[.][0-9]+)(?:[Ee][+-]?[0-9]+)?$/.test(response.value)||!Number.isFinite(Number(response.value))||Number(response.value)<=0)throw Error("ifc.depth.stale");const unit=readDepthLengthUnit(response.unit);if(!unit||this.#edition==="IFC2X3"&&unit.kind!=="si")throw Error("ifc.depth.unit");return {...response,unit}})}
  edit(edit: EditionEdit, control: IfcIoControl): Promise<EditionChange> { if(edit.kind==="setWallDepth"||edit.kind==="setColumnDepth"||edit.kind==="replaceOccurrenceMaterial"||edit.kind==="setPrivateTypeLabel"||edit.kind==="setPrivateLabel"||edit.kind==="setPrivateScalar"||edit.kind==="forkIdentifier")return Promise.reject(Error("ifc.label.revision-required")); const captured={...edit}; return this.#ordered(control,c=>this.#edit(captured,c)); }
  setColumnDepthStagedAtRevision(expectedRevision:string,edit:Extract<EditionEdit,{kind:"setColumnDepth"}>,stage:(scene:GeometryScene,representation:bigint)=>Promise<(change:Extract<EditionChange,{kind:"column-depth"}>)=>void>,fresh:()=>boolean,control:IfcIoControl):Promise<boolean>{if(this.#edition!=="IFC4"||!expectedRevision||edit.kind!=="setColumnDepth"||typeof edit.product!=="bigint"||edit.product<1n||typeof edit.value!=="string")return Promise.reject(Error("ifc.depth.input"));const value=readColumnDepthLexeme(edit.value);if(value===undefined)return Promise.reject(Error("ifc.depth.value"));const captured={...edit,value};return this.#ordered(control,async owned=>{if(this.#edits.length>=16384)throw Error("ifc.depth.capacity");if(this.#state?.revision!==expectedRevision||!fresh())throw Error("ifc.depth.stale");await this.#resume(owned);if(!fresh())throw Error("ifc.depth.stale");const revision=this.#state!.revision,prepared=await this.#request({kind:"prepare-column-depth",revision,product:captured.product,value:captured.value},owned);if(prepared.kind!=="column-depth-prepared"||prepared.revision!==revision||prepared.product!==captured.product||prepared.scene.status!=="complete"||prepared.scene.meshes.length!==1||prepared.scene.meshes[0]?.product!==captured.product||prepared.scene.meshes[0]?.representation!==prepared.representation)throw Error("ifc.depth.preparation");if("unchanged" in prepared)return false;const publish=await stage(prepared.scene,prepared.representation);owned.signal?.throwIfAborted();if(this.#state!.revision!==revision||!fresh())throw Error("ifc.depth.stale");const response=await this.#request({kind:"commit-column-depth",revision,token:prepared.token},owned),change=response.kind==="edited"?response.change:undefined,signature=(scene:GeometryScene)=>JSON.stringify(scene.meshes.map(m=>[m.product.toString(),m.representation.toString(),m.vertices,m.triangles]));if(response.kind!=="edited"||!change||!("kind" in change)||change.kind!=="column-depth"||change.id!==prepared.solid||change.product!==captured.product||change.representation!==prepared.representation||change.sourceOriginal!==prepared.sourceOriginal||change.value!==captured.value||signature(change.scene)!==signature(prepared.scene)||response.state.revision===revision||!fresh()){this.#closeWorker();return false}this.#edits.push(captured);this.#state=response.state;publish(change);return true})}
  setWallDepthStagedAtRevision(expectedRevision:string,edit:Extract<EditionEdit,{kind:"setWallDepth"}>,stage:(scene:GeometryScene,representation:bigint)=>Promise<(change:Extract<EditionChange,{kind:"wall-depth"}>)=>void>,fresh:()=>boolean,control:IfcIoControl):Promise<boolean>{if((this.#edition!=="IFC2X3"&&this.#edition!=="IFC4")||!expectedRevision||edit.kind!=="setWallDepth"||typeof edit.product!=="bigint"||edit.product<1n||typeof edit.value!=="string")return Promise.reject(Error("ifc.depth.input"));const captured={...edit};return this.#ordered(control,async owned=>{if(this.#edits.length>=16384)throw Error("ifc.depth.capacity");if(this.#state?.revision!==expectedRevision||!fresh())throw Error("ifc.depth.stale");await this.#resume(owned);if(!fresh())throw Error("ifc.depth.stale");const revision=this.#state!.revision,prepared=await this.#request({kind:"prepare-wall-depth",revision,product:captured.product,value:captured.value},owned);if(prepared.kind!=="wall-depth-prepared"||prepared.revision!==revision||prepared.product!==captured.product||prepared.scene.status!=="complete"||prepared.scene.meshes.length!==1||prepared.scene.meshes[0]?.product!==captured.product||prepared.scene.meshes[0]?.representation!==prepared.representation)throw Error("ifc.depth.preparation");if("unchanged" in prepared)return false;const publish=await stage(prepared.scene,prepared.representation);owned.signal?.throwIfAborted();if(this.#state!.revision!==revision||!fresh())throw Error("ifc.depth.stale");const response=await this.#request({kind:"commit-wall-depth",revision,token:prepared.token},owned),change=response.kind==="edited"?response.change:undefined,signature=(scene:GeometryScene)=>JSON.stringify(scene.meshes.map(m=>[m.product.toString(),m.representation.toString(),m.vertices,m.triangles]));if(response.kind!=="edited"||!change||!("kind" in change)||change.kind!=="wall-depth"||change.id!==prepared.solid||change.product!==captured.product||change.representation!==prepared.representation||change.sourceOriginal!==prepared.sourceOriginal||change.value!==captured.value||signature(change.scene)!==signature(prepared.scene)||response.state.revision===revision||!fresh()){this.#closeWorker();return false}this.#edits.push(captured);this.#state=response.state;publish(change);return true})}

  historyDepthStaged(
    direction: "undo" | "redo",
    stage: (scene:GeometryScene, representation:bigint) => Promise<(change:Extract<EditionChange,{kind:"wall-depth"|"column-depth"}>)=>void>,
    fresh: () => boolean,
    control: IfcIoControl,
  ): Promise<EditionChange|undefined> {
    return this.#ordered(control,async owned => {
      if (this.#edits.length >= 16384) throw Error("ifc.depth.capacity");
      await this.#resume(owned);
      const revision = this.#state!.revision;
      if (!fresh()) throw Error("ifc.depth.stale");
      const hadWallEdits = this.#edition === "IFC2X3" || this.#edits.some(edit => edit.kind === "setWallDepth");
      const wall = hadWallEdits ? await this.#request({kind:"prepare-wall-depth-history",revision,direction},owned) : undefined;
      if (wall && wall.kind !== "wall-depth-prepared" &&
        (wall.kind !== "wall-depth-history-prepared" || wall.revision !== revision || wall.nonDepth !== true)) {
        throw Error("ifc.depth.preparation");
      }
      const prepared = wall?.kind === "wall-depth-prepared" ? wall : this.#edition === "IFC4"
        ? await this.#request({kind:"prepare-column-depth-history",revision,direction},owned) : undefined;
      if (!prepared || prepared.kind === "column-depth-history-prepared" && prepared.revision === revision && prepared.nonDepth === true) {
        owned.signal?.throwIfAborted();
        if (this.#state!.revision !== revision || !fresh()) throw Error("ifc.depth.stale");
        return this.#edit({kind:direction},owned,revision);
      }
      if ((prepared.kind !== "wall-depth-prepared" && prepared.kind !== "column-depth-prepared") ||
          prepared.revision !== revision || "unchanged" in prepared || prepared.scene.status !== "complete" ||
          prepared.scene.meshes.length !== 1 || prepared.scene.meshes[0]?.product !== prepared.product ||
          prepared.scene.meshes[0]?.representation !== prepared.representation) {
        throw Error("ifc.depth.preparation");
      }
      const kind = prepared.kind === "wall-depth-prepared" ? "wall-depth" : "column-depth";
      const publish = await stage(prepared.scene,prepared.representation);
      owned.signal?.throwIfAborted();
      if (this.#state!.revision !== revision || !fresh()) throw Error("ifc.depth.stale");
      const response = await this.#request({
        kind: kind === "wall-depth" ? "commit-wall-depth" : "commit-column-depth",
        revision,token:prepared.token,
      },owned);
      const change = response.kind === "edited" ? response.change : undefined;
      const signature = (scene:GeometryScene) => JSON.stringify(scene.meshes.map(mesh => [
        mesh.product.toString(),mesh.representation.toString(),mesh.vertices,mesh.triangles,
      ]));
      if (response.kind !== "edited" || !change || !("kind" in change) || change.kind !== kind ||
          change.id !== prepared.solid || change.product !== prepared.product ||
          change.representation !== prepared.representation || change.sourceOriginal !== prepared.sourceOriginal ||
          signature(change.scene) !== signature(prepared.scene) || response.state.revision === revision || !fresh()) {
        this.#closeWorker();
        return;
      }
      this.#edits.push({kind:direction});
      this.#state = response.state;
      publish(change);
      return change;
    });
  }
  forkIdentifierAtRevision(revision:string,edit:Extract<EditionEdit,{kind:"forkIdentifier"}>,control:IfcIoControl):Promise<EditionChange>{if(typeof revision!=="string"||!revision||edit.kind!=="forkIdentifier"||typeof edit.value!=="string"||edit.value.length>32767||!edit.value.isWellFormed()||![edit.product,edit.relation,edit.set,edit.property].every(id=>typeof id==="bigint"&&id>0n))return Promise.reject(Error("ifc.fork.input"));const captured={kind:"forkIdentifier" as const,product:edit.product,relation:edit.relation,set:edit.set,property:edit.property,value:edit.value};return this.#ordered(control,c=>this.#edit(captured,c,revision));}
  inspectLayer2(product:bigint,requestId:string,control:IfcIoControl){if(this.#edition!=="IFC2X3"||!requestId||requestId.length>128||typeof product!=="bigint"||product<=0n)return Promise.reject(Error("ifc.layer2.input"));return this.#ordered(control,async owned=>{await this.#resume(owned);const revision=this.#state!.revision,response=await this.#request({kind:"layer2-inspection",revision,product,requestId},owned);owned.signal?.throwIfAborted();if(response.kind!=="layer-usage"||response.revision!==revision||response.requestId!==requestId||response.product!==product||typeof response.relation!=="bigint"||response.relation<=0n||response.relation>18446744073709551615n||!Number.isSafeInteger(response.affected)||response.affected<1||response.affected>4096||!validLayer2(response.usage))throw Error("ifc.layer2.stale");return response})}
  inspectPrivateMaterial(product:bigint,requestId:string,control:IfcIoControl){if(this.#edition!=="IFC2X3"||!requestId||requestId.length>128||typeof product!=="bigint"||product<=0n)return Promise.reject(Error("ifc.material.input"));return this.#ordered(control,async owned=>{await this.#resume(owned);const revision=this.#state!.revision,response=await this.#request({kind:"material-inspection",revision,product,requestId},owned);owned.signal?.throwIfAborted();if(response.kind!=="material-eligibility"||!response.eligible||response.revision!==revision||response.requestId!==requestId||response.product!==product||typeof response.relation!=="bigint"||response.relation<=0n||typeof response.material!=="bigint"||response.material<=0n||typeof response.value!=="string")throw Error("ifc.material.stale");validateLabelPayload({value:response.value},"IFC2X3");return response})}
  editPrivateMaterialAtRevision(revision:string,edit:Extract<EditionEdit,{kind:"setPrivateMaterial"}>,control:IfcIoControl):Promise<EditionChange>{if(this.#edition!=="IFC2X3"||!revision||edit.kind!=="setPrivateMaterial"||typeof edit.value!=="string"||![edit.product,edit.relation,edit.material].every(id=>typeof id==="bigint"&&id>0n))return Promise.reject(Error("ifc.material.input"));const captured={...edit};return this.#ordered(control,c=>this.#edit(captured,c,revision))}
  inspectOccurrenceMaterial(occurrence:bigint,requestId:string,control:IfcIoControl){if(this.#edition!=="IFC4"||!requestId||requestId.length>128||typeof occurrence!=="bigint"||occurrence<=0n)return Promise.reject(Error("ifc.occurrence-material.input"));return this.#ordered(control,async owned=>{await this.#resume(owned);const revision=this.#state!.revision,response=await this.#request({kind:"occurrence-material-inspection",revision,occurrence,requestId},owned);owned.signal?.throwIfAborted();if(response.kind!=="occurrence-material"||response.revision!==revision||response.requestId!==requestId||response.occurrence!==occurrence||![response.occurrence,response.relation,response.material].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)||new Set([response.occurrence,response.relation,response.material]).size!==3||typeof response.value!=="string")throw Error("ifc.occurrence-material.stale");if(response.scope==="occurrence"){if(!Number.isSafeInteger(response.affected)||response.affected<1||(response.layerUsage!==undefined&&!validLayerUsage(response.layerUsage,response.material))||(response.replacementChoices!==undefined&&(!Array.isArray(response.replacementChoices)||response.replacementChoices.length<1||response.replacementChoices.length>256||response.layerUsage!==undefined||response.affected!==1||response.replacementChoices.some(row=>!row||typeof row.id!=="bigint"||row.id<1n||row.id>18446744073709551615n||row.id===response.material||typeof row.name!=="string"||row.name.length>510||!row.name.trim()||[...row.name].length>255)||new Set(response.replacementChoices.map(row=>row.id)).size!==response.replacementChoices.length||typeof response.replacementChoicesTruncated!=="boolean"))||(response.replacementChoices===undefined&&response.replacementChoicesTruncated!==undefined))throw Error("ifc.occurrence-material.stale")}else if(response.scope==="type"){if(![response.type,response.typeRelation].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)||new Set([response.occurrence,response.type,response.typeRelation,response.relation,response.material]).size!==5||!Number.isSafeInteger(response.occurrences)||response.occurrences<1||typeof response.editable!=="boolean")throw Error("ifc.occurrence-material.stale")}else throw Error("ifc.occurrence-material.stale");validateLabelPayload({value:response.value},"IFC4");return response})}
  inspectInheritedTypeMaterial(occurrence:bigint,requestId:string,control:IfcIoControl){if(this.#edition!=="IFC4"||!requestId||requestId.length>128||typeof occurrence!=="bigint"||occurrence<=0n)return Promise.reject(Error("ifc.inherited-material.input"));return this.#ordered(control,async owned=>{await this.#resume(owned);const revision=this.#state!.revision,response=await this.#request({kind:"inherited-material-inspection",revision,occurrence,requestId},owned);owned.signal?.throwIfAborted();if(response.kind!=="inherited-material"||response.revision!==revision||response.requestId!==requestId||response.occurrence!==occurrence||![response.type,response.typeRelation,response.relation,response.material].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)||new Set([response.occurrence,response.type,response.typeRelation,response.relation,response.material]).size!==5||!Number.isSafeInteger(response.occurrences)||response.occurrences<1||typeof response.editable!=="boolean"||typeof response.value!=="string")throw Error("ifc.inherited-material.stale");validateLabelPayload({value:response.value},"IFC4");return response})}
  inspectTypeLayer(type:bigint,requestId:string,control:IfcIoControl){if(this.#edition!=="IFC4"||!requestId||requestId.length>128||typeof type!=="bigint"||type<=0n)return Promise.reject(Error("ifc.type-layer.input"));return this.#ordered(control,async owned=>{await this.#resume(owned);const revision=this.#state!.revision,response=await this.#request({kind:"type-layer-inspection",revision,type,requestId},owned);owned.signal?.throwIfAborted();if(response.kind!=="type-layer-display"||response.revision!==revision||response.requestId!==requestId||response.type!==type||typeof response.relation!=="bigint"||response.relation<=0n||response.relation>18446744073709551615n||!Number.isSafeInteger(response.occurrences)||response.occurrences<0||response.occurrences>131072||!validTypeLayerSet(response.set)||new Set([type,response.relation,response.set.id]).size!==3)throw Error("ifc.type-layer.stale");return response})}
  inspectTypeMaterialDisplay(type:bigint,requestId:string,control:IfcIoControl){if(this.#edition!=="IFC4"||!requestId||requestId.length>128||typeof type!=="bigint"||type<=0n)return Promise.reject(Error("ifc.type-material.input"));return this.#ordered(control,async owned=>{await this.#resume(owned);const revision=this.#state!.revision,response=await this.#request({kind:"type-material-display",revision,type,requestId},owned);owned.signal?.throwIfAborted();if(response.kind!=="type-material-display"||response.revision!==revision||response.requestId!==requestId||response.type!==type||![response.type,response.relation,response.material].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)||new Set([response.type,response.relation,response.material]).size!==3||!Number.isSafeInteger(response.occurrences)||response.occurrences<0||typeof response.editable!=="boolean"||typeof response.value!=="string")throw Error("ifc.type-material.stale");validateLabelPayload({value:response.value},"IFC4");return response})}
  inspectPrivateTypeMaterial(type:bigint,requestId:string,control:IfcIoControl){if(this.#edition!=="IFC4"||!requestId||requestId.length>128||typeof type!=="bigint"||type<=0n)return Promise.reject(Error("ifc.type-material.input"));return this.#ordered(control,async owned=>{await this.#resume(owned);const revision=this.#state!.revision,response=await this.#request({kind:"type-material-inspection",revision,type,requestId},owned);owned.signal?.throwIfAborted();if(response.kind!=="type-material-eligibility"||!response.eligible||response.revision!==revision||response.requestId!==requestId||response.type!==type||typeof response.relation!=="bigint"||response.relation<=0n||typeof response.material!=="bigint"||response.material<=0n||!Number.isSafeInteger(response.occurrences)||response.occurrences<0||typeof response.value!=="string")throw Error("ifc.type-material.stale");validateLabelPayload({value:response.value},"IFC4");return response})}
  replaceOccurrenceMaterialAtRevision(revision:string,edit:Extract<EditionEdit,{kind:"replaceOccurrenceMaterial"}>,control:IfcIoControl):Promise<EditionChange>{const ids=[edit.product,edit.relation,edit.original,edit.replacement];if(this.#edition!=="IFC4"&&this.#edition!=="IFC2X3"||!revision||edit.kind!=="replaceOccurrenceMaterial"||ids.some(id=>typeof id!=="bigint"||id<1n||id>18446744073709551615n)||new Set(ids).size!==4)return Promise.reject(Error("ifc.material-replace.input"));const captured={...edit};return this.#ordered(control,c=>this.#edit(captured,c,revision))}
  editPrivateTypeMaterialAtRevision(revision:string,edit:Extract<EditionEdit,{kind:"setPrivateTypeMaterial"}>,control:IfcIoControl):Promise<EditionChange>{if(this.#edition!=="IFC4"||!revision||edit.kind!=="setPrivateTypeMaterial"||typeof edit.value!=="string"||![edit.type,edit.relation,edit.material].every(id=>typeof id==="bigint"&&id>0n))return Promise.reject(Error("ifc.type-material.input"));const captured={...edit};return this.#ordered(control,c=>this.#edit(captured,c,revision))}
  editPrivateScalarAtRevision(revision:string,edit:Extract<EditionEdit,{kind:"setPrivateScalar"}>,control:IfcIoControl):Promise<EditionChange>{if(typeof revision!=="string"||!revision||edit.kind!=="setPrivateScalar")return Promise.reject(Error("ifc.scalar.input"));let value:PrivateScalarValue;try{value=validatePrivateScalar(edit.value);}catch(error){return Promise.reject(error);}const captured={kind:"setPrivateScalar" as const,product:edit.product,set:edit.set,relation:edit.relation,property:edit.property,value};return this.#ordered(control,c=>this.#edit(captured,c,revision));}
  editTypeLabelAtRevision(revision:string,edit:Extract<EditionEdit,{kind:"setPrivateTypeLabel"}>,control:IfcIoControl):Promise<EditionChange>{if(this.#edition!=="IFC4"||typeof revision!=="string"||!revision||edit.kind!=="setPrivateTypeLabel"||typeof edit.value!=="string"||![edit.type,edit.set,edit.property].every(id=>typeof id==="bigint"&&id>0n))return Promise.reject(Error("ifc.type-label.input"));const captured={kind:"setPrivateTypeLabel" as const,type:edit.type,set:edit.set,property:edit.property,value:edit.value};return this.#ordered(control,c=>this.#edit(captured,c,revision));}
  editPropertyAtRevision(revision:string,edit:Extract<EditionEdit,{kind:"setPrivateLabel"}>,control:IfcIoControl):Promise<EditionChange> { if(typeof revision!=="string"||!revision||edit.kind!=="setPrivateLabel"||typeof edit.value!=="string")return Promise.reject(Error("ifc.label.input"));if(edit.value.length>(this.#edition==="IFC4"?IFC4_LABEL_MAX_CODE_UNITS:IFC_LABEL_MAX_CODE_UNITS))return Promise.reject(Error("ifc.label.length"));const captured={...edit};return this.#ordered(control,c=>this.#edit(captured,c,revision)); }
  async #edit(edit: EditionEdit, control: IfcIoControl, expectedRevision?:string): Promise<EditionChange> {
    if (this.#edits.length >= 16_384) throw new Error("IFC edit history limit reached");
    await this.#resume(control);
    if(expectedRevision!==undefined&&this.#state!.revision!==expectedRevision)throw Error("ifc.label.stale");
    const response = await this.#request({ kind: "edit", revision: this.#state!.revision, edit }, control);
    if (response.kind !== "edited") throw new Error("Missing IFC edit acknowledgement");
    if(edit.kind==="replaceOccurrenceMaterial"){const change=response.change;if(!("kind" in change)||change.kind!=="material-replacement"||change.id!==edit.relation||change.product!==edit.product||change.relation!==edit.relation||change.original!==edit.original||change.replacement!==edit.replacement||change.value!==edit.replacement||typeof change.sourceOriginal!=="bigint"||change.sourceOriginal<1n||change.sourceOriginal>18446744073709551615n||response.state.revision===this.#state!.revision){this.#closeWorker();throw Error("ifc.material-replace.acknowledgement")}}
    if(edit.kind==="setColumnDepth"){const change=response.change;if(!("kind" in change)||change.kind!=="column-depth"||change.product!==edit.product||change.value!==edit.value||typeof change.id!=="bigint"||typeof change.representation!=="bigint"||change.scene.status!=="complete"||change.scene.meshes.length!==1||change.scene.meshes[0]?.product!==edit.product||change.scene.meshes[0]?.representation!==change.representation){this.#closeWorker();throw Error("ifc.depth.acknowledgement")}}
    if(edit.kind==="setPrivateTypeMaterial"){const change=response.change;if(!("kind" in change)||change.kind!=="type-material"||change.id!==edit.material||change.type!==edit.type||change.relation!==edit.relation||change.material!==edit.material||change.value!==edit.value){this.#closeWorker();throw Error("ifc.type-material.acknowledgement")}}
    if(edit.kind==="setPrivateMaterial"){const change=response.change;if(!("kind" in change)||change.kind!=="material-name"||change.id!==edit.material||change.product!==edit.product||change.relation!==edit.relation||change.material!==edit.material||change.value!==edit.value){this.#closeWorker();throw Error("ifc.material.acknowledgement")}}
    if(edit.kind==="setPrivateTypeLabel"){const change=response.change;if(!("kind" in change)||change.kind!=="type-property"||change.id!==edit.property||change.type!==edit.type||change.set!==edit.set||change.property!==edit.property||change.value!==edit.value){this.#closeWorker();throw Error("ifc.type-label.acknowledgement");}}
    if(edit.kind==="setPrivateLabel"){const change=response.change;if(!("kind" in change)||change.kind!=="property"||change.id!==edit.property||change.property!==edit.property||change.product!==edit.product||change.set!==edit.set||change.relation!==edit.relation||change.value!==edit.value){this.#closeWorker();throw Error("ifc.label.acknowledgement");}}
    if(edit.kind==="setPrivateScalar"){const change=response.change;if(!("kind" in change)||change.kind!=="property-scalar"||change.id!==edit.property||change.property!==edit.property||change.product!==edit.product||change.set!==edit.set||change.relation!==edit.relation||change.value.kind!==edit.value.kind||change.value.value!==edit.value.value){this.#closeWorker();throw Error("ifc.scalar.acknowledgement");}}
    if(edit.kind==="forkIdentifier"){const change=response.change;if(!("kind" in change)||change.kind!=="fork-property"||change.product!==edit.product||change.relation!==edit.relation||change.set!==edit.set||change.property!==edit.property||change.after!==edit.value||change.direction!=="set"||!Array.isArray(change.membersBefore)||change.membersBefore.length<1||change.membersBefore.length>4096||change.membersBefore.some(id=>typeof id!=="bigint"||id<=0n||id>18446744073709551615n)||new Set(change.membersBefore).size!==change.membersBefore.length||!change.membersBefore.includes(edit.property)||typeof change.before!=="string"||(!change.unchanged&&(typeof change.newProperty!=="bigint"||change.newProperty<=0n))){this.#closeWorker();throw Error("ifc.fork.acknowledgement")}}
    const noOp="kind" in response.change&&(response.change.kind==="column-depth"||response.change.kind==="type-material"||response.change.kind==="material-name"||response.change.kind==="type-property"||response.change.kind==="property"||response.change.kind==="property-scalar"||response.change.kind==="fork-property")&&response.change.unchanged===true;
    if(noOp){if(!(edit.kind==="setColumnDepth"||edit.kind==="setPrivateTypeMaterial"||edit.kind==="setPrivateMaterial"||edit.kind==="forkIdentifier"||edit.kind==="setPrivateTypeLabel"||edit.kind==="setPrivateLabel"||edit.kind==="setPrivateScalar"&&(edit.value.kind==="real"||edit.value.kind==="positive-length"||edit.value.kind==="quantity-length"||edit.value.kind==="quantity-area"||edit.value.kind==="quantity-volume"||edit.value.kind==="count"||edit.value.kind==="length"||edit.value.kind==="area"||edit.value.kind==="volume"||edit.value.kind==="angle"||edit.value.kind==="temperature"||edit.value.kind==="mass"||edit.value.kind==="normalised-ratio"||edit.value.kind==="identifier"))||response.state.revision!==this.#state!.revision||response.state.canUndo!==this.#state!.canUndo||response.state.canRedo!==this.#state!.canRedo){this.#closeWorker();throw Error("ifc.scalar.acknowledgement")}}
    else {if((edit.kind==="setColumnDepth"||edit.kind==="forkIdentifier"||edit.kind==="setPrivateTypeLabel"||edit.kind==="setPrivateLabel"||edit.kind==="setPrivateScalar"&&edit.value.kind==="real")&&response.state.revision===this.#state!.revision){this.#closeWorker();throw Error("ifc.scalar.acknowledgement")}this.#edits.push(edit);}
    this.#state = response.state;
    return response.change;
  }

  /** 🗂️ Lazily read revision-fenced hierarchy from the recoverable edition worker. */
  readSpatial(control: IfcIoControl): Promise<SpatialIndex> { return this.#ordered(control,c=>this.#readSpatial(c)); }
  async #readSpatial(control: IfcIoControl): Promise<SpatialIndex> {
    await this.#resume(control);
    const response = await this.#request({ kind: "spatial", revision: this.#state!.revision }, control);
    if (response.kind !== "spatial") throw new Error("Missing IFC hierarchy");
    return response.index;
  }

  save(control: IfcIoControl): Promise<Blob> { return this.#ordered(control,c=>this.#save(c)); }
  async #save(control: IfcIoControl): Promise<Blob> {
    control.signal?.throwIfAborted();
    if (!this.canUndo) return this.#original;
    await this.#resume(control);
    const response = await this.#request({ kind: "export", revision: this.#state!.revision }, control);
    if (response.kind !== "exported") throw new Error("Missing IFC export");
    return response.file;
  }

  #ordered<T>(control:IfcIoControl,task:(control:IfcIoControl)=>Promise<T>):Promise<T> {
    const signal=control.signal??new AbortController().signal;
    return this.#operations.run(signal,owned=>task({...control,signal:owned}));
  }
  checkPrivateScalar(revision:string,address:{product:bigint;set:bigint;relation:bigint;property:bigint},requestId:string,expected:"IFCBOOLEAN"|"IFCLOGICAL"|"IFCINTEGER"|"IFCTEXT"|"IFCREAL"|"IFCPOSITIVELENGTHMEASURE"|"IFCCOUNTMEASURE"|"IFCLENGTHMEASURE"|"IFCAREAMEASURE"|"IFCVOLUMEMEASURE"|"IFCPLANEANGLEMEASURE"|"IFCTHERMODYNAMICTEMPERATUREMEASURE"|"IFCMASSMEASURE"|"IFCNORMALISEDRATIOMEASURE"|"IFCIDENTIFIER"|"IFCQUANTITYLENGTH"|"IFCQUANTITYAREA"|"IFCQUANTITYVOLUME",control:IfcIoControl){const captured={product:address.product,set:address.set,relation:address.relation,property:address.property};if(typeof revision!=="string"||!revision||typeof requestId!=="string"||!requestId||requestId.length>128||expected!=="IFCBOOLEAN"&&expected!=="IFCLOGICAL"&&expected!=="IFCINTEGER"&&expected!=="IFCTEXT"&&expected!=="IFCREAL"&&expected!=="IFCPOSITIVELENGTHMEASURE"&&expected!=="IFCCOUNTMEASURE"&&expected!=="IFCLENGTHMEASURE"&&expected!=="IFCAREAMEASURE"&&expected!=="IFCVOLUMEMEASURE"&&expected!=="IFCPLANEANGLEMEASURE"&&expected!=="IFCTHERMODYNAMICTEMPERATUREMEASURE"&&expected!=="IFCMASSMEASURE"&&expected!=="IFCNORMALISEDRATIOMEASURE"&&expected!=="IFCIDENTIFIER"&&expected!=="IFCQUANTITYLENGTH"&&expected!=="IFCQUANTITYAREA"&&expected!=="IFCQUANTITYVOLUME")return Promise.reject(Error("ifc.scalar.input"));return this.#ordered(control,async owned=>{await this.#resume(owned);if(this.#state!.revision!==revision)throw Error("ifc.label.stale");const response=await this.#request({kind:"property-scalar-eligibility",revision,requestId,...captured,expected},owned);owned.signal?.throwIfAborted();if(response.kind!=="property-scalar-eligibility"||!response.eligible||response.revision!==revision||response.requestId!==requestId||response.product!==captured.product||response.set!==captured.set||response.relation!==captured.relation||response.property!==captured.property)throw Error("ifc.label.stale");const value=validatePrivateScalar(response.value);if(value.kind!==(expected==="IFCBOOLEAN"?"boolean":expected==="IFCLOGICAL"?"logical":expected==="IFCTEXT"?"text":expected==="IFCQUANTITYLENGTH"?"quantity-length":expected==="IFCQUANTITYAREA"?"quantity-area":expected==="IFCQUANTITYVOLUME"?"quantity-volume":expected==="IFCREAL"?"real":expected==="IFCPOSITIVELENGTHMEASURE"?"positive-length":expected==="IFCCOUNTMEASURE"?"count":expected==="IFCLENGTHMEASURE"?"length":expected==="IFCAREAMEASURE"?"area":expected==="IFCVOLUMEMEASURE"?"volume":expected==="IFCPLANEANGLEMEASURE"?"angle":expected==="IFCTHERMODYNAMICTEMPERATUREMEASURE"?"temperature":expected==="IFCMASSMEASURE"?"mass":expected==="IFCNORMALISEDRATIOMEASURE"?"normalised-ratio":expected==="IFCIDENTIFIER"?"identifier":"integer"))throw Error("ifc.scalar.type");return {...response,value};});}
  checkPrivateTypeLabel(revision:string,address:{type:bigint;set:bigint;property:bigint},requestId:string,control:IfcIoControl){const captured={type:address.type,set:address.set,property:address.property};if(this.#edition!=="IFC4"||!revision||!requestId||requestId.length>128||![captured.type,captured.set,captured.property].every(id=>typeof id==="bigint"&&id>0n))return Promise.reject(Error("ifc.type-label.input"));return this.#ordered(control,async owned=>{await this.#resume(owned);if(this.#state!.revision!==revision)throw Error("ifc.type-label.stale");const response=await this.#request({kind:"type-property-eligibility",revision,requestId,...captured},owned);owned.signal?.throwIfAborted();if(response.kind!=="type-property-eligibility"||!response.eligible||response.revision!==revision||response.requestId!==requestId||response.type!==captured.type||response.set!==captured.set||response.property!==captured.property||typeof response.value!=="string"||!Number.isSafeInteger(response.occurrences)||response.occurrences<0||response.occurrences>131072)throw Error("ifc.type-label.stale");return response;});}
  checkPrivateLabel(revision:string,address:{product:bigint;set:bigint;relation:bigint;property:bigint},requestId:string,control:IfcIoControl){
    const captured={product:address.product,set:address.set,relation:address.relation,property:address.property};if(typeof revision!=="string"||!revision||typeof requestId!=="string"||!requestId||requestId.length>128)return Promise.reject(Error("ifc.label.input"));
    return this.#ordered(control,async owned=>{await this.#resume(owned);if(this.#state!.revision!==revision)throw Error("ifc.label.stale");const response=await this.#request({kind:"property-eligibility",revision,requestId,...captured},owned);owned.signal?.throwIfAborted();if(response.kind!=="property-eligibility"||!response.eligible||response.revision!==revision||response.requestId!==requestId||response.product!==captured.product||response.set!==captured.set||response.relation!==captured.relation||response.property!==captured.property||typeof response.value!=="string")throw Error("ifc.label.stale");return response;});
  }
  readProperties(product:bigint,requestId:string,control:IfcIoControl):Promise<PropertyQueryResult> {
    if(typeof product!=="bigint"||product<=0n||product>18446744073709551615n||typeof requestId!=="string"||!requestId)return Promise.reject(Error("IFC property request invalid"));
    return this.#ordered(control,async owned=>{
      await this.#resume(owned);
      const revision=this.#state!.revision;
      const response=await this.#request({kind:"properties",revision,product,requestId},owned);
      owned.signal?.throwIfAborted();
      if(response.kind!=="properties"||response.revision!==revision||response.product!==product||response.requestId!==requestId||response.truncated!==false)throw Error("IFC property response changed");
      return response;
    });
  }
  async #resume(control: IfcIoControl): Promise<void> {
    if (!this.#worker) await this.#connect(false, control);
  }

  async #connect(preview: boolean, control: IfcIoControl): Promise<Extract<EditionResponse, { kind: "opened" }>> {
    this.#closeWorker();
    const url = ifcWorkerUrl();
    this.#worker = new Worker(url, { type: "module" });
    const worker = this.#worker, generation = this.#generation;
    try {
      const response = await this.#request({ kind: "open", edition: this.#edition, source: this.#original, preview, replay: this.#edits }, control);
      if (worker !== this.#worker || generation !== this.#generation) throw new Error("IFC edition session superseded");
      if (response.kind !== "opened") throw new Error("Invalid IFC worker response");
      this.#state = response.state;
      return response;
    } catch (failure) {
      if (worker === this.#worker && generation === this.#generation) this.#closeWorker();
      throw failure;
    }
  }

  #request(request: EditionSessionRequest, control: IfcIoControl): Promise<EditionResponse> {
    return new Promise((resolve, reject) => {
      control.signal?.throwIfAborted();
      const worker = this.#worker;
      if (!worker) { reject(new Error("IFC edition session closed")); return; }
      if (this.#pending) { reject(new Error("IFC edition session busy")); return; }
      const generation = this.#generation;
      let settled = false;
      let phase="",completed=-1;
      let deadline:IfcLivenessDeadline|undefined;
      const dispose = () => {
        deadline?.close();
        control.signal?.removeEventListener("abort", cancel);
        worker.onmessage = null;
        worker.onerror = null;
        worker.onmessageerror = null;
        if (this.#pending?.worker === worker) this.#pending = undefined;
      };
      const fail = (failure: unknown) => {
        if (settled) return;
        settled = true;
        dispose();
        if (this.#worker === worker && this.#generation === generation) this.#closeWorker();
        reject(failure);
      };
      if(request.kind==="open"&&request.preview===true)deadline=new IfcLivenessDeadline(ifcLivenessClock,()=>fail(new IfcWorkerLivenessError()));
      this.#pending = { worker, fail };
      const cancel = () => fail(control.signal?.reason);
      control.signal?.addEventListener("abort", cancel, { once: true });
      worker.onmessage = ({ data }: MessageEvent<EditionMessage>) => {
        if (settled || this.#worker !== worker || this.#generation !== generation) return;
        const invalid=()=>fail(new IfcEditionResponseError());
        if(!editionRecord(data)){invalid();return}
        if(data.kind==="progress"){
          if(!editionProgress(data)){invalid();return}
          if(deadline&&(data.phase!==phase||data.completed>completed)){phase=data.phase;completed=data.completed;deadline.progress()}
          try{control.progress?.(data)}catch(failure){fail(failure)}
          return;
        }
        if(data.kind==="error"){
          if(typeof data.message!=="string"||(data.encoding!==undefined&&typeof data.encoding!=="boolean")){invalid();return}
          settled=true;
          dispose();
          reject(data.encoding?new IfcUtf8Error():new Error(data.message));
          return;
        }
        if(!validEditionReply(request,data)){invalid();return}
        settled=true;
        dispose();
        resolve(data);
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
/** 🧵 Read a private raw IFC4.3 snapshot and preview in a fresh versioned worker. */
export async function readIfc4x3WorkerPreview(source:string,control:Pick<IfcIoControl,"signal"|"progress">&{sourceIdentity?:true}={}):Promise<{snapshot:IfcSnapshot;geometry:IfcExchangeOutcome<IfcTriangleMesh[]>;sourceIdentity?:string}> {
 if(typeof source!=="string")throw new TypeError("IFC STEP text is required");
 control.signal?.throwIfAborted();
 const url=ifcWorkerUrl();
 let worker:Worker;
 try{worker=new Worker(url,{type:"module"});}
 catch(failure){throw new IfcWorkerUnavailableError(failure instanceof Error?failure.message:String(failure));}
 return new Promise((resolve,reject)=>{
  let done=false,ready=false;
  let phase="",completed=-1;
  let deadline:IfcLivenessDeadline;
  const defineEntity=Object.defineProperty,isArray=Array.isArray;
  let snapshot:IfcSnapshot|undefined,expectedCount=-1,expectedBatches=-1,sequence=0;
  const ack=(sequence:number)=>worker.postMessage({kind:"ifc4x3-ack",sequence} satisfies EditionRequest);
  const dispose=()=>{deadline?.close();control.signal?.removeEventListener("abort",cancel);worker.onmessage=null;worker.onerror=null;worker.onmessageerror=null;worker.terminate();};
  const fail=(failure:unknown)=>{if(done)return;done=true;dispose();reject(failure);};
  const cancel=()=>fail(control.signal?.reason);
  deadline=new IfcLivenessDeadline(ifcLivenessClock,()=>fail(new IfcWorkerLivenessError()));
  control.signal?.addEventListener("abort",cancel,{once:true});
  worker.onmessage=({data}:MessageEvent<EditionMessage>)=>{
   if(done)return;
   if(!data||typeof data!=="object"){fail(new Error("Invalid IFC preview worker response"));return;}
   if(!ready){
    if(data.kind!=="detect-ready"){fail(new Error("Invalid IFC preview worker response"));return;}
    ready=true;deadline.ready();
    try{control.signal?.throwIfAborted();worker.postMessage({kind:"ifc4x3-preview",source,...control.sourceIdentity?{sourceIdentity:true as const}:{}} satisfies EditionRequest);}catch(failure){fail(failure);}
    return;
   }
   if(data.kind==="progress"){
    if(typeof data.phase!=="string"||!Number.isFinite(data.completed)||!Number.isFinite(data.total)||data.completed<0||data.total<0){fail(new Error("Invalid IFC preview worker response"));return;}
    if(data.phase!==phase||data.completed>completed){phase=data.phase;completed=data.completed;deadline.progress()}
    try{control.progress?.(data);control.signal?.throwIfAborted();}catch(failure){fail(failure);}return;
   }
   if(data.kind==="ifc4x3-header"){
    if(snapshot||!data.header||!Number.isSafeInteger(data.count)||data.count<0||data.count>1_000_000||!Number.isSafeInteger(data.batches)||data.batches<0||data.batches>data.count){fail(new Error("Invalid IFC preview header"));return;}
    deadline.progress();snapshot={schema:"stdio.ifc",header:data.header,entities:[]};expectedCount=data.count;expectedBatches=data.batches;
    try{control.signal?.throwIfAborted();ack(-1);}catch(failure){fail(failure)}return;
   }
   if(data.kind==="ifc4x3-batch"){
    if(!snapshot||data.sequence!==sequence||sequence>=expectedBatches||data.start!==snapshot.entities.length||!isArray(data.entities)||!data.entities.length||snapshot.entities.length+data.entities.length>expectedCount){fail(new Error("Invalid IFC preview batch"));return;}
    deadline.progress();try{control.signal?.throwIfAborted();for(let i=0;i<data.entities.length;i++)defineEntity(snapshot.entities,snapshot.entities.length,{value:data.entities[i],writable:true,enumerable:true,configurable:true});control.progress?.({phase:"snapshot-transfer",completed:snapshot.entities.length,total:expectedCount});control.signal?.throwIfAborted();ack(sequence++);}catch(failure){fail(failure)}return;
   }
   if(data.kind==="ifc4x3-complete"){
    if(!snapshot||sequence!==expectedBatches||snapshot.entities.length!==expectedCount||!data.geometry||!["lossless","geometry","partial","unsupported"].includes(data.geometry.fidelity)||!Array.isArray(data.geometry.diagnostics)||(data.geometry.artifact!==undefined&&!Array.isArray(data.geometry.artifact))){fail(new Error("Invalid IFC preview completion"));return;}
    try{control.signal?.throwIfAborted();}catch(failure){fail(failure);return;}done=true;dispose();resolve({snapshot,geometry:data.geometry,sourceIdentity:data.sourceIdentity});return;
   }
   if(data.kind==="ifc4x3-error"){
    if(typeof data.message!=="string"){fail(new Error("Invalid IFC preview worker response"));return;}
    if(typeof data.code==="string"&&typeof data.offset==="number"&&Number.isSafeInteger(data.offset)&&data.offset>=0){
     const error=new IfcStepError(data.code,"",data.offset);error.message=data.message;fail(error);
    }else fail(new Error(data.message));
    return;
   }
   if(data.kind==="error"){fail(new Error(typeof data.message==="string"?data.message:"Invalid IFC preview worker response"));return;}
   if(data.kind!=="ifc4x3-preview"||snapshot||!data.snapshot||data.snapshot.schema!=="stdio.ifc"||!data.snapshot.header||!Array.isArray(data.snapshot.entities)||!data.geometry||!["lossless","geometry","partial","unsupported"].includes(data.geometry.fidelity)||!Array.isArray(data.geometry.diagnostics)||(data.geometry.artifact!==undefined&&!Array.isArray(data.geometry.artifact))){fail(new Error("Invalid IFC preview worker response"));return;}
   try{control.signal?.throwIfAborted();}catch(failure){fail(failure);return;}
   done=true;dispose();resolve({snapshot:data.snapshot,geometry:data.geometry,sourceIdentity:data.sourceIdentity});
  };
  worker.onerror=event=>fail(ready?new Error(event.message||"IFC preview worker failed"):new IfcWorkerUnavailableError(event.message||"IFC preview worker failed to start"));
  worker.onmessageerror=()=>fail(ready?new Error("IFC preview worker could not transfer the model"):new IfcWorkerUnavailableError("IFC preview worker could not start"));
  try{control.signal?.throwIfAborted();}catch(failure){fail(failure);return;}
  try{worker.postMessage({kind:"detect-ready"} satisfies EditionRequest);}catch(failure){fail(new IfcWorkerUnavailableError(failure instanceof Error?failure.message:String(failure)));}
 });
}

async function detectIfcEditionWorker(source:Blob,control:IfcIoControl):Promise<IfcEdition>{
 control.signal?.throwIfAborted();
 const url=ifcWorkerUrl();
 let worker:Worker;
 try { worker=new Worker(url,{type:"module"}); }
 catch(failure){throw new IfcWorkerStartupError(failure instanceof Error?failure.message:String(failure));}
 return new Promise((resolve,reject)=>{
  let done=false,ready=false;
  let phase="",completed=-1;
  let deadline:IfcLivenessDeadline;
  const dispose=()=>{deadline?.close();control.signal?.removeEventListener("abort",cancel);worker.onmessage=null;worker.onerror=null;worker.onmessageerror=null;worker.terminate();};
  const fail=(failure:unknown)=>{if(done)return;done=true;dispose();reject(failure);};
  const cancel=()=>fail(control.signal?.reason);
  deadline=new IfcLivenessDeadline(ifcLivenessClock,()=>fail(new IfcWorkerLivenessError()));
  control.signal?.addEventListener("abort",cancel,{once:true});
  worker.onmessage=({data}:MessageEvent<EditionMessage>)=>{
   if(done)return;
   if(!data || typeof data!=="object"){fail(new Error("Invalid IFC edition worker response"));return;}
   if(!ready){
    if(data.kind!=="detect-ready"){fail(new Error("Invalid IFC edition worker response"));return;}
    ready=true;deadline.ready();
    try{control.signal?.throwIfAborted();worker.postMessage({kind:"detect",source} satisfies EditionRequest);}catch(failure){fail(failure);}
    return;
   }
   if(data.kind==="progress"){if(typeof data.phase!=="string"||!Number.isFinite(data.completed)||!Number.isFinite(data.total)||data.completed<0||data.total<0){fail(new Error("Invalid IFC edition worker response"));return;}if(data.phase!==phase||data.completed>completed){phase=data.phase;completed=data.completed;deadline.progress()}try{control.progress?.(data);}catch(failure){fail(failure);}return;}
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
