import {readDepthLengthUnit,depthLengthSymbol,type DepthLengthUnit} from "../../../../../🔎️details/✏️edit/depth-length-unit.ts";
import {parseScalarDraft,type EarlierScalarValue} from "./earlier-property-scalar-ui.ts";
export type EarlierPropertyOwner = Readonly<{model: object; session: object; selection: object; product: bigint}>;
export type EarlierPropertyValue = {kind: "label"; value: string} | {kind: "scalar"; type: string; value: string} | {kind: "unset"} | {kind: "quantity" | "measure"; type: string; value: string; unit: {kind:"project"} | {kind:"explicit"; id:bigint} | {kind:"resolved";id:bigint;via:"project"|"explicit";dimension:"length"|"area"|"volume"|"angle"|"temperature"|"temperature-celsius"|"mass";scale10:number} | {kind:"conversion-length";id:bigint;via:"project";dimension:"length";unit:Extract<DepthLengthUnit,{kind:"conversion"}>}} | {kind: "unsupported"};
export type EarlierPropertyOwnership = {kind: "occurrence"; relation: bigint} | {kind: "type"; type: bigint; viaRelation?: bigint};
export type EarlierPropertyRow = Readonly<{ownership: EarlierPropertyOwnership; set: bigint; property: bigint; setName: string; name: string; value: EarlierPropertyValue; editable: boolean}>;
export type EarlierPropertyQuery = {kind: "properties"; requestId: string; revision: string; product: bigint; rows: readonly EarlierPropertyRow[]; truncated: boolean};
export type EarlierPropertyEdit = {kind:"setPrivateTypeLabel";type:bigint;set:bigint;property:bigint;value:string}|{kind: "setPrivateLabel"; product: bigint; relation: bigint; set: bigint; property: bigint; value: string}|{kind:"setPrivateScalar";product:bigint;relation:bigint;set:bigint;property:bigint;value:EarlierScalarValue};
export type EarlierPropertyChange = {kind:"type-property";id:bigint;type:bigint;set:bigint;property:bigint;slot:number;value:string;unchanged?:true}|{kind: "property"; id: bigint; product: bigint; set: bigint; relation: bigint; property: bigint; slot: number; value: string; unchanged?:true}|{kind:"property-scalar";id:bigint;product:bigint;set:bigint;relation:bigint;property:bigint;slot:number;value:EarlierScalarValue;unchanged?:true};
export type EarlierPropertyControl = {signal: AbortSignal; progress?: (event: {phase: string; completed: number; total: number}) => void};
type HeldLabelPort={capture:(revision:string,tuple:{product:bigint;relation:bigint;set:bigint;property:bigint},control:EarlierPropertyControl)=>Promise<object>;recheck:(handle:object,control:EarlierPropertyControl)=>Promise<{revision:string;value:string}>;apply:(handle:object,revision:string,tuple:{product:bigint;relation:bigint;set:bigint;property:bigint},value:string,control:EarlierPropertyControl)=>Promise<Extract<EarlierPropertyChange,{kind:"property"}>>;discard:(handle:object)=>Promise<void>};
export interface EarlierPropertyPort {
 heldLabel?:HeldLabelPort;
 canEditReportedQuantity:boolean;
 canEditTypeLabel:boolean;
 checkPrivateTypeLabel(revision:string,tuple:{type:bigint;set:bigint;property:bigint},requestId:string,control:EarlierPropertyControl):Promise<{kind:"type-property-eligibility";revision:string;requestId:string;type:bigint;set:bigint;property:bigint;value:string;occurrences:number;eligible:true}>;
 editTypeLabelAtRevision(revision:string,edit:Extract<EarlierPropertyEdit,{kind:"setPrivateTypeLabel"}>,control:EarlierPropertyControl):Promise<Extract<EarlierPropertyChange,{kind:"type-property"}>>;
 canForkIdentifier:boolean;
 forkIdentifierAtRevision(revision:string,edit:{kind:"forkIdentifier";product:bigint;relation:bigint;set:bigint;property:bigint;value:string},control:EarlierPropertyControl):Promise<{kind:"fork-property";product:bigint;relation:bigint;set:bigint;property:bigint;before:string;after:string;direction:"set"|"undo"|"redo";newProperty?:bigint;unchanged?:true}>;
 readProperties(product: bigint, requestId: string, control: EarlierPropertyControl): Promise<EarlierPropertyQuery>;
 checkPrivateLabel(revision:string, tuple:{product:bigint;set:bigint;relation:bigint;property:bigint}, requestId:string, control:EarlierPropertyControl):Promise<{kind:"property-eligibility";revision:string;requestId:string;product:bigint;set:bigint;relation:bigint;property:bigint;value:string;eligible:true}>;
 checkPrivateScalar(revision:string,tuple:{product:bigint;set:bigint;relation:bigint;property:bigint},requestId:string,type:"IFCBOOLEAN"|"IFCLOGICAL"|"IFCINTEGER"|"IFCTEXT"|"IFCREAL"|"IFCPOSITIVELENGTHMEASURE"|"IFCCOUNTMEASURE"|"IFCLENGTHMEASURE"|"IFCAREAMEASURE"|"IFCVOLUMEMEASURE"|"IFCPLANEANGLEMEASURE"|"IFCTHERMODYNAMICTEMPERATUREMEASURE"|"IFCMASSMEASURE"|"IFCNORMALISEDRATIOMEASURE"|"IFCIDENTIFIER"|"IFCQUANTITYLENGTH"|"IFCQUANTITYAREA"|"IFCQUANTITYVOLUME",control:EarlierPropertyControl):Promise<{kind:"property-scalar-eligibility";revision:string;requestId:string;product:bigint;set:bigint;relation:bigint;property:bigint;value:EarlierScalarValue;eligible:true}>;
 editPropertyAtRevision(revision:string,edit:Extract<EarlierPropertyEdit,{kind:"setPrivateLabel"}>,control:EarlierPropertyControl):Promise<Extract<EarlierPropertyChange,{kind:"property"}>>;
 editPrivateScalarAtRevision(revision:string,edit:Extract<EarlierPropertyEdit,{kind:"setPrivateScalar"}>,control:EarlierPropertyControl):Promise<Extract<EarlierPropertyChange,{kind:"property-scalar"}>>;
}
export type EarlierPropertySwitch = {origin:HTMLElement;fresh:()=>boolean;commit:()=>void};
export type EarlierPropertyCommit = {owner: EarlierPropertyOwner; revision: string; edit: EarlierPropertyEdit; change: EarlierPropertyChange};
type Language = "en" | "de";
type Phase = "idle" | "querying" | "ready" | "applying" | "failed" | "limited" | "checking" | "stale" | "invalid" | "ineligible" | "cancelled" | "applied" | "commitFailed";
const propertyLabels = {
 en: {revalidate:"Recheck retained draft",revalidateFailed:"The property changed or could not be rechecked. Your draft is retained.",fork:"Edit as a local copy",forkApply:"Apply local copy",forkCancel:"Cancel local copy",forkNote:"Only a shared Identifier in an exclusively occurrence-owned set of up to 4096 properties is eligible. Up to 64 local copies per document can be active. Eligibility is checked on apply; an unchanged value creates no copy.",inspect:"Inspect properties", check:"Check editing", checking:"Checking edit eligibility", ineligible:"This property cannot be edited.", stale:"Selection or revision changed. Inspect again.",staleDraft:"Model changed. Your draft is retained. Inspect properties to refresh.",staleRecheck:"Model changed. Your draft is retained. Recheck it before applying.", invalid:"The value is invalid or too long.", cancel:"Cancel property operation", readOnly:"Read-only", binary64:"Binary64 approximation", parsedDecimal:"Parsed decimal", projectUnit:"Project unit unresolved", resolvedProject:"Project unit", resolvedExplicit:"Explicit unit", explicitUnit:"Explicit unit reference", unset:"Not set", unsupported:"Unsupported value", unavailable:"Properties unavailable", limited:"Property operation limit reached", loading:"Inspecting properties", applying:"Applying property", cancelled:"Property operation cancelled", applied:"Property updated. Inspect again.", commitFailed:"Edit acknowledged; the view could not update.", empty:"No properties", previous:"Previous properties", next:"Next properties"},
 de: {revalidate:"Entwurf erneut prüfen",revalidateFailed:"Die Eigenschaft wurde geändert oder konnte nicht erneut geprüft werden. Ihr Entwurf bleibt erhalten.",fork:"Als lokale Kopie bearbeiten",forkApply:"Lokale Kopie anwenden",forkCancel:"Lokale Kopie abbrechen",forkNote:"Nur ein gemeinsam verwendeter Identifier in einem ausschließlich dem Vorkommen gehörenden Satz mit bis zu 4096 Eigenschaften ist zulässig. Pro Dokument können bis zu 64 lokale Kopien aktiv sein. Die Zulässigkeit wird beim Anwenden geprüft; ein unveränderter Wert erzeugt keine Kopie.",inspect:"Eigenschaften untersuchen", check:"Bearbeitung prüfen", checking:"Bearbeitbarkeit wird geprüft", ineligible:"Diese Eigenschaft kann nicht bearbeitet werden.", stale:"Auswahl oder Version geändert. Erneut prüfen.",staleDraft:"Das Modell wurde geändert. Ihr Entwurf bleibt erhalten. Untersuchen Sie die Eigenschaften erneut.",staleRecheck:"Das Modell wurde geändert. Ihr Entwurf bleibt erhalten. Prüfen Sie ihn vor dem Anwenden erneut.", invalid:"Der Wert ist ungültig oder zu lang.", cancel:"Eigenschaftsvorgang abbrechen", readOnly:"Schreibgeschützt", binary64:"Binär64-Näherungswert", parsedDecimal:"Gelesener Dezimalwert", projectUnit:"Projekteinheit ungeklärt", resolvedProject:"Projekteinheit", resolvedExplicit:"Explizite Einheit", explicitUnit:"Expliziter Einheitenverweis", unset:"Nicht gesetzt", unsupported:"Nicht unterstützter Wert", unavailable:"Eigenschaften nicht verfügbar", limited:"Grenze für Eigenschaften erreicht", loading:"Eigenschaften werden untersucht", applying:"Eigenschaft wird angewendet", cancelled:"Eigenschaftsvorgang abgebrochen", applied:"Eigenschaft aktualisiert. Erneut untersuchen.", commitFailed:"Änderung bestätigt; die Ansicht konnte nicht aktualisiert werden.", empty:"Keine Eigenschaften", previous:"Vorherige Eigenschaften", next:"Nächste Eigenschaften"},
} as const;
const maxId = 18446744073709551615n, pageSize = 256;
const scalarType=(row:EarlierPropertyRow|undefined,quantityEnabled=false):"IFCBOOLEAN"|"IFCLOGICAL"|"IFCINTEGER"|"IFCTEXT"|"IFCREAL"|"IFCPOSITIVELENGTHMEASURE"|"IFCCOUNTMEASURE"|"IFCLENGTHMEASURE"|"IFCAREAMEASURE"|"IFCVOLUMEMEASURE"|"IFCPLANEANGLEMEASURE"|"IFCTHERMODYNAMICTEMPERATUREMEASURE"|"IFCMASSMEASURE"|"IFCNORMALISEDRATIOMEASURE"|"IFCIDENTIFIER"|"IFCQUANTITYLENGTH"|"IFCQUANTITYAREA"|"IFCQUANTITYVOLUME"|undefined=>quantityEnabled&&row?.value.kind==="quantity"&&row.value.unit.kind==="resolved"&&row.value.unit.via==="project"&&(row.value.type==="IFCQUANTITYLENGTH"&&row.value.unit.dimension==="length"||row.value.type==="IFCQUANTITYAREA"&&row.value.unit.dimension==="area"||row.value.type==="IFCQUANTITYVOLUME"&&row.value.unit.dimension==="volume")?row.value.type as "IFCQUANTITYLENGTH"|"IFCQUANTITYAREA"|"IFCQUANTITYVOLUME":row?.value.kind==="measure"&&row.value.type==="IFCMASSMEASURE"&&row.value.unit.kind==="resolved"&&row.value.unit.dimension==="mass"?"IFCMASSMEASURE":row?.value.kind==="measure"&&row.value.type==="IFCTHERMODYNAMICTEMPERATUREMEASURE"&&row.value.unit.kind==="resolved"&&(row.value.unit.dimension==="temperature"||row.value.unit.dimension==="temperature-celsius")?"IFCTHERMODYNAMICTEMPERATUREMEASURE":row?.value.kind==="measure"&&row.value.type==="IFCPLANEANGLEMEASURE"?"IFCPLANEANGLEMEASURE":row?.value.kind==="measure"&&row.value.type==="IFCVOLUMEMEASURE"?"IFCVOLUMEMEASURE":row?.value.kind==="measure"&&row.value.type==="IFCAREAMEASURE"?"IFCAREAMEASURE":row?.value.kind==="measure"&&row.value.type==="IFCLENGTHMEASURE"?"IFCLENGTHMEASURE":row?.value.kind==="measure"&&row.value.type==="IFCPOSITIVELENGTHMEASURE"?"IFCPOSITIVELENGTHMEASURE":row?.value.kind==="scalar"&&(row.value.type==="IFCBOOLEAN"||row.value.type==="IFCLOGICAL"||row.value.type==="IFCINTEGER"||row.value.type==="IFCTEXT"||row.value.type==="IFCIDENTIFIER"||row.value.type==="IFCREAL"||row.value.type==="IFCCOUNTMEASURE"||row.value.type==="IFCNORMALISEDRATIOMEASURE")?row.value.type:undefined;
const sameScalar=(a:EarlierScalarValue,b:EarlierScalarValue)=>a.kind===b.kind&&a.value===b.value;
function sameScalarSource(before: EarlierPropertyValue, after: EarlierPropertyValue): boolean {
 if ("type" in before && "type" in after && before.kind===after.kind && before.type===after.type && before.value===after.value) {
  if (before.kind==="scalar") return true;
  if (after.kind==="scalar") return false;
  const a=before.unit,b=after.unit;
  if (a.kind==="project") return b.kind==="project";
  if (a.kind==="explicit") return b.kind==="explicit" && a.id===b.id;
  return a.kind==="resolved" && b.kind==="resolved" && a.id===b.id && a.via===b.via && a.dimension===b.dimension && a.scale10===b.scale10;
 }
 return false;
}
const idValid = (id: unknown): id is bigint => typeof id === "bigint" && id > 0n && id <= maxId;
const rowKey = (row: EarlierPropertyRow) => row.ownership.kind === "occurrence" ? `o:${row.ownership.relation}:${row.set}:${row.property}` : `t:${row.ownership.type}:${row.ownership.viaRelation ?? ""}:${row.set}:${row.property}`;
/** 🔢 Render a bounded exact coefficient-times-ten-power decimal without binary floating point. */
function displayQuantityDecimal(value:string):string|undefined {
 if(value.length>4115)return;
 const match=/^(-?)(\d{1,4096})e(-?\d{1,16})$/.exec(value);if(!match)return;
 const sign=match[1]!,raw=match[2]!,exponent=BigInt(match[3]!);
 if(exponent>9007199254740991n||exponent< -9007199254740991n)return;
 let digits=raw.replace(/^0+/, '');if(!digits)return sign+'0';
 const trailing=/0+$/.exec(digits)?.[0].length??0;
 if(trailing)digits=digits.slice(0,-trailing);
 const power=exponent+BigInt(trailing),point=BigInt(digits.length)+power,signLength=BigInt(sign.length);
 if(power>=0n&&BigInt(digits.length)+power+signLength<=96n)return sign+digits+'0'.repeat(Number(power));
 if(power<0n&&point>0n&&BigInt(digits.length)+1n+signLength<=96n){const i=Number(point);return sign+digits.slice(0,i)+'.'+digits.slice(i);}
 if(point<=0n&&2n-point+BigInt(digits.length)+signLength<=96n)return sign+'0.'+'0'.repeat(Number(-point))+digits;
 const scientific=power+BigInt(digits.length)-1n;
 return sign+digits[0]+(digits.length>1?'.'+digits.slice(1):'')+'e'+scientific.toString();
}

const rowText = (row: EarlierPropertyRow | undefined) => row?.value.kind === "measure" && (row.value.type === "IFCTHERMALTRANSMITTANCEMEASURE" || row.value.type === "IFCTHERMODYNAMICTEMPERATUREMEASURE") ? row.value.value : row?.value.kind === "quantity" || row?.value.kind === "measure" ? displayQuantityDecimal((row.value.type==="IFCLENGTHMEASURE"||row.value.type==="IFCAREAMEASURE"||row.value.type==="IFCVOLUMEMEASURE"||row.value.type==="IFCPLANEANGLEMEASURE")?row.value.value.replace(".E","e"):row.value.value) ?? row.value.value : row?.value.kind === "label" || row?.value.kind === "scalar" ? row.value.value : "";
function sameOwner(a: EarlierPropertyOwner | undefined, b: EarlierPropertyOwner | undefined): boolean {
 return !!a && !!b && a.model === b.model && a.session === b.session && a.selection === b.selection && a.product === b.product;
}
async function copyValidRows(value: unknown, limit: number, signal: AbortSignal, progress: (completed:number,total:number)=>void): Promise<EarlierPropertyRow[] | undefined> {
 if (!Array.isArray(value) || value.length > limit) return;
 const seen = new Set<string>(), result: EarlierPropertyRow[] = [], total = value.length;
 for (let index = 0; index < total; index++) {
  signal.throwIfAborted();
  const row = value[index];
  if (!row || typeof row !== "object" || (!row.ownership || (row.ownership.kind === "occurrence" ? !idValid(row.ownership.relation) : row.ownership.kind === "type" ? !idValid(row.ownership.type) || (row.ownership.viaRelation !== undefined && !idValid(row.ownership.viaRelation)) || row.editable : true)) || !idValid(row.set) || !idValid(row.property) || typeof row.setName !== "string" || typeof row.name !== "string" || typeof row.editable !== "boolean" || !row.value || typeof row.value !== "object") return;
  if (row.value.kind === "label") { if (typeof row.value.value !== "string") return; }
  else if (row.value.kind === "scalar") { if(typeof row.value.type !== "string" || typeof row.value.value !== "string" || row.editable) return; }
  else if ((row.value.kind === "quantity" || row.value.kind === "measure")) { if (typeof row.value.type !== "string" || typeof row.value.value !== "string" || row.editable || !row.value.unit || (row.value.unit.kind !== "project" && !(row.value.unit.kind === "conversion-length" && row.value.kind === "quantity" && row.value.type === "IFCQUANTITYLENGTH" && row.value.unit.via === "project" && row.value.unit.dimension === "length" && idValid(row.value.unit.id) && readDepthLengthUnit(row.value.unit.unit)?.kind === "conversion") && !(row.value.unit.kind === "explicit" && idValid(row.value.unit.id)) && !(row.value.unit.kind === "resolved" && idValid(row.value.unit.id) && (row.value.unit.via === "project" || row.value.unit.via === "explicit") && (row.value.unit.dimension === "length" || row.value.unit.dimension === "area" || row.value.unit.dimension === "volume" || row.value.unit.dimension === "angle" || row.value.unit.dimension === "temperature" || row.value.unit.dimension === "temperature-celsius" || row.value.unit.dimension === "mass") && Number.isInteger(row.value.unit.scale10) && (row.value.unit.dimension === "mass" ? [-3,0].includes(row.value.unit.scale10) : row.value.unit.dimension === "length" ? [-18,-15,-12,-9,-6,-3,-2,-1,0,1,2,3,6,9,12,15,18].includes(row.value.unit.scale10) : row.value.unit.scale10 === 0)))) return; }
  else if (row.value.kind !== "unset" && row.value.kind !== "unsupported") return;
  else if (row.editable) return;
  const key = rowKey(row); if (seen.has(key)) return; seen.add(key);
  result.push({...row,ownership:{...row.ownership},value:{...row.value}});
  if ((index + 1) % pageSize === 0 && index + 1 < total) { progress(index + 1,total); await new Promise<void>(resolve => setTimeout(resolve,0)); }
 }
 signal.throwIfAborted();
 if (value.length !== total) return;
 return result;
}

/** 🧭 Attach an earlier-edition property view to the existing inspector controls. */
export function createEarlierPropertyPanel(doc: Document, portFor: (session: object) => EarlierPropertyPort | undefined, onCommit: (commit: EarlierPropertyCommit) => void, maxRows: number, allowEditing: boolean, requestSwitch:(intent:EarlierPropertySwitch)=>void, onDraftChange:()=>void) {
 if (!Number.isSafeInteger(maxRows) || maxRows < 1) throw Error("Invalid property row limit");
 const get = <T extends HTMLElement>(id: string): T => { const element = doc.getElementById(id); if (!element) throw Error("Missing property control #" + id); return element as T; };
 const group=get<HTMLElement>("property-edit"),inspectButton=get<HTMLButtonElement>("inspect-properties"),form=get<HTMLFormElement>("property-form"),selector=get<HTMLSelectElement>("property-selector"),value=get<HTMLTextAreaElement>("property-value"),apply=get<HTMLButtonElement>("property-apply"),status=get<HTMLElement>("property-status"),type=get<HTMLElement>("property-type"),pages=get<HTMLElement>("property-pages"),previous=get<HTMLButtonElement>("property-previous"),next=get<HTMLButtonElement>("property-next"),textField=get<HTMLElement>("property-text-field"),numberField=get<HTMLElement>("property-number-field"),booleanField=get<HTMLElement>("property-boolean-field");
 const number=get<HTMLInputElement>("property-number"),boolean=get<HTMLSelectElement>("property-boolean");
 const cancel=doc.createElement("button");cancel.type="button";cancel.id="earlier-property-cancel";cancel.hidden=true;inspectButton.insertAdjacentElement("afterend",cancel);
 const revalidateButton=doc.createElement("button");revalidateButton.type="button";revalidateButton.id="earlier-property-revalidate";revalidateButton.hidden=true;inspectButton.insertAdjacentElement("afterend",revalidateButton);
 const checkButton=doc.createElement("button");checkButton.type="button";checkButton.id="earlier-property-check";checkButton.hidden=true;inspectButton.insertAdjacentElement("afterend",checkButton);
 const forkButton=doc.createElement("button"),forkCancel=doc.createElement("button"),forkNote=doc.createElement("p");forkCancel.type="button";forkCancel.id="earlier-property-fork-cancel";forkCancel.hidden=true;forkButton.type="button";forkButton.id="earlier-property-fork";forkButton.hidden=true;forkNote.id="earlier-property-fork-note";forkNote.hidden=true;forkButton.setAttribute("aria-describedby",forkNote.id);checkButton.insertAdjacentElement("afterend",forkButton);forkButton.insertAdjacentElement("afterend",forkCancel);forkCancel.insertAdjacentElement("afterend",forkNote);
 const quantityNote=doc.createElement("p"),numberDescription=number.getAttribute("aria-describedby");quantityNote.id="earlier-quantity-note";quantityNote.hidden=true;numberField.insertAdjacentElement("afterend",quantityNote);
 const typeNote=doc.createElement("p");typeNote.id="earlier-type-scope";typeNote.setAttribute("role","status");typeNote.hidden=true;checkButton.insertAdjacentElement("afterend",typeNote);
 let retained:{handle:object;key:string;port:HeldLabelPort;rechecked:boolean}|undefined,retainedFailed=false;
 let retainedScalarKey: string | undefined;
 let typeCount:number|undefined;
 let forkMode=false;
 let eligible="";
 let owner: EarlierPropertyOwner | undefined,language: Language | undefined,locked=false,phase:Phase="idle",rows:EarlierPropertyRow[]=[],revision:string|undefined,selected="",draft="",draftLanguage:Language|undefined,page=0,work="",serial=0n,active:AbortController|undefined,disposed=false;
 const busy=()=>phase==="querying"||phase==="applying"||phase==="checking";
 const currentRow=()=>rows.find(row=>rowKey(row)===selected);
 const directType=(row:EarlierPropertyRow|undefined)=>!!owner&&!!row&&row.ownership.kind==="type"&&row.ownership.viaRelation===undefined&&row.ownership.type===owner.product&&row.value.kind==="label"&&!!portFor(owner.session)?.canEditTypeLabel;
 const cancelActive=()=>{serial++;active?.abort();active=undefined;};
 const dropRetained=()=>{const old=retained;retained=undefined;retainedScalarKey=undefined;retainedFailed=false;if(old)void Promise.resolve().then(()=>old.port.discard(old.handle)).catch(()=>{})};
 let renderedOptions: {rows:typeof rows;page:number;language:Language|undefined;eligible:string}|undefined;
 const render=()=>{
  onDraftChange();
  if(!owner){revalidateButton.hidden=true;quantityNote.hidden=true;if(numberDescription===null)number.removeAttribute("aria-describedby");else number.setAttribute("aria-describedby",numberDescription);typeNote.hidden=true;renderedOptions=undefined;cancel.hidden=true;checkButton.hidden=true;forkButton.hidden=true;forkCancel.hidden=true;forkNote.hidden=true;return;}
  const text=language && propertyLabels[language],pending=busy(),row=currentRow(),canEdit=!!row&&allowEditing&&eligible===rowKey(row);
  const canRecheck=!!retained||retainedScalarKey===selected;
  revalidateButton.hidden=!canRecheck||!(phase==="stale"||phase==="checking"&&revision===undefined);revalidateButton.disabled=locked||pending||!text;if(text)revalidateButton.textContent=text.revalidate;
  group.hidden=!owner;
  const querying = phase === "querying";
  const staleDraft=phase==="stale"&&revision===undefined&&rows.length>0;
  inspectButton.disabled = !owner || !text || locked || pending && !querying;
  if (querying && !inspectButton.disabled) inspectButton.setAttribute("aria-disabled", "true");
  else inspectButton.removeAttribute("aria-disabled");
  cancel.hidden=!pending;
  cancel.disabled=false;
  inspectButton.setAttribute("aria-busy",String(pending));
  checkButton.hidden=!allowEditing||!row||!(directType(row)||row.ownership.kind==="occurrence"&&(row.value.kind==="label"||!!scalarType(row,!!owner&&!!portFor(owner.session)?.canEditReportedQuantity)));
   typeNote.hidden=!directType(row)||eligible!==rowKey(row!)||typeCount===undefined;typeNote.textContent=typeNote.hidden||!language?"":language==="de"?`Dieser Typ ist ${typeCount} Vorkommen zugewiesen; ihre geerbten Werte können sich ändern.`:`This type is assigned to ${typeCount} occurrences; their inherited values may change.`;
  const checking = phase === "checking";
  checkButton.disabled = locked || pending && !checking || forkMode || !revision || !text;
  if (checking && !checkButton.disabled) checkButton.setAttribute("aria-disabled", "true");
  else checkButton.removeAttribute("aria-disabled");
  if(text)checkButton.textContent=text.check;
  const canFork=!!row&&row.ownership.kind==="occurrence"&&row.value.kind==="scalar"&&row.value.type==="IFCIDENTIFIER"&&eligible!==rowKey(row)&&!!portFor(owner.session)?.canForkIdentifier&&allowEditing;forkButton.hidden=!canFork;forkNote.hidden=!canFork;forkCancel.hidden=!canFork||!forkMode;forkCancel.disabled=locked||pending;forkButton.disabled=phase!=="applying"&&(locked||pending)||!revision||!text;if(phase==="applying"&&!forkButton.disabled)forkButton.setAttribute("aria-disabled","true");else forkButton.removeAttribute("aria-disabled");if(text){forkButton.textContent=forkMode?text.forkApply:text.fork;forkNote.textContent=text.forkNote;forkCancel.textContent=text.forkCancel;}
  if(text){inspectButton.textContent=text.inspect;cancel.textContent=text.cancel;previous.textContent=text.previous;next.textContent=text.next;}
  form.hidden=rows.length===0;selector.disabled=locked||pending||!text||staleDraft;pages.hidden=rows.length<=pageSize;
  previous.disabled=locked||pending||staleDraft||page===0;next.disabled=locked||pending||staleDraft||(page+1)*pageSize>=rows.length;
  if(renderedOptions?.rows!==rows||renderedOptions.page!==page||renderedOptions.language!==language||renderedOptions.eligible!==eligible){
   const visible=rows.slice(page*pageSize,(page+1)*pageSize);
   const stable=renderedOptions?.rows===rows&&renderedOptions.page===page&&renderedOptions.eligible===eligible&&selector.options.length===visible.length&&visible.every((item,index)=>selector.options[index]?.value===rowKey(item));
   const options=visible.map((item,index)=>{
    const option=stable?selector.options[index]!:doc.createElement("option"),key=rowKey(item);
    if(!stable)option.value=key;
    option.textContent=(item.setName||"#"+item.set)+" · "+item.name+(eligible===key&&allowEditing?"":text?" ("+text.readOnly+")":"");
    return option;
   });
   if(!stable)selector.replaceChildren(...options);
   renderedOptions={rows,page,language,eligible};
  }
  if(selected&&selector.value!==selected)selector.value=selected;
  const kind=scalarType(row,!!owner&&!!portFor(owner.session)?.canEditReportedQuantity);quantityNote.hidden=kind!=="IFCQUANTITYLENGTH"&&kind!=="IFCQUANTITYAREA"&&kind!=="IFCQUANTITYVOLUME"||!language;quantityNote.textContent=language==="de"?"Die Bearbeitung dieser angegebenen Menge ändert die Modellgeometrie nicht.":language==="en"?"Editing this reported quantity does not change model geometry.":"";if(quantityNote.hidden){if(numberDescription===null)number.removeAttribute("aria-describedby");else number.setAttribute("aria-describedby",numberDescription)}else number.setAttribute("aria-describedby",[numberDescription,quantityNote.id].filter(Boolean).join(" "));textField.hidden=!row||!!kind&&kind!=="IFCTEXT"&&kind!=="IFCIDENTIFIER";numberField.hidden=kind!=="IFCQUANTITYLENGTH"&&kind!=="IFCQUANTITYAREA"&&kind!=="IFCQUANTITYVOLUME"&&kind!=="IFCINTEGER"&&kind!=="IFCREAL"&&kind!=="IFCPOSITIVELENGTHMEASURE"&&kind!=="IFCCOUNTMEASURE"&&kind!=="IFCLENGTHMEASURE"&&kind!=="IFCAREAMEASURE"&&kind!=="IFCVOLUMEMEASURE"&&kind!=="IFCPLANEANGLEMEASURE"&&kind!=="IFCTHERMODYNAMICTEMPERATUREMEASURE"&&kind!=="IFCMASSMEASURE"&&kind!=="IFCNORMALISEDRATIOMEASURE";booleanField.hidden=kind!=="IFCBOOLEAN"&&kind!=="IFCLOGICAL";const unknown=get<HTMLOptionElement>("property-unknown");unknown.hidden=kind!=="IFCLOGICAL";unknown.disabled=kind!=="IFCLOGICAL";if(value.value!==draft)value.value=draft;if(number.value!==draft)number.value=draft;if(boolean.value!==draft)boolean.value=draft;number.inputMode=kind==="IFCQUANTITYLENGTH"||kind==="IFCQUANTITYAREA"||kind==="IFCQUANTITYVOLUME"||kind==="IFCREAL"||kind==="IFCPOSITIVELENGTHMEASURE"||kind==="IFCCOUNTMEASURE"||kind==="IFCLENGTHMEASURE"||kind==="IFCAREAMEASURE"||kind==="IFCVOLUMEMEASURE"||kind==="IFCPLANEANGLEMEASURE"||kind==="IFCTHERMODYNAMICTEMPERATUREMEASURE"||kind==="IFCMASSMEASURE"||kind==="IFCNORMALISEDRATIOMEASURE"?"decimal":"numeric";value.readOnly=locked||pending||!(canEdit||forkMode&&canFork);number.readOnly=locked||pending||!canEdit;boolean.disabled=locked||pending||!canEdit;apply.disabled=locked||pending||forkMode||!canEdit||!revision||!text;type.textContent=row?.value.kind==="label"?"IfcLabel":row?.value.kind==="scalar"?row.value.type+(row.value.type==="IFCREAL"&&text?" · "+text.binary64:""):(row?.value.kind==="quantity"||row?.value.kind==="measure")&&text?row.value.type+" · "+text.parsedDecimal+" · "+(row.value.unit.kind==="project"?text.projectUnit:row.value.unit.kind==="explicit"?text.explicitUnit+" #"+row.value.unit.id:row.value.unit.kind==="conversion-length"?text.resolvedProject+": "+depthLengthSymbol(row.value.unit.unit):(row.value.unit.via==="project"?text.resolvedProject:text.resolvedExplicit)+": "+(row.value.unit.dimension==="area"?"m²":row.value.unit.dimension==="volume"?"m³":row.value.unit.dimension==="angle"?"rad":row.value.unit.dimension==="temperature"?"K":row.value.unit.dimension==="temperature-celsius"?"°C":row.value.unit.dimension==="mass"?(row.value.unit.scale10===0?"kg":"g"):({[-18]:"a",[-15]:"f",[-12]:"p",[-9]:"n",[-6]:"µ",[-3]:"m",[-2]:"c",[-1]:"d",[0]:"",[1]:"da",[2]:"h",[3]:"k",[6]:"M",[9]:"G",[12]:"T",[15]:"P",[18]:"E"} as Record<number,string>)[row.value.unit.scale10]+"m")):"";
  status.textContent=!text?"":phase==="querying"?text.loading+(work?" · "+work:""):phase==="checking"?text.checking+(work?" · "+work:""):phase==="applying"?text.applying:phase==="stale"?(retainedFailed?text.revalidateFailed:staleDraft?(canRecheck?text.staleRecheck:text.staleDraft):text.stale):phase==="invalid"?text.invalid:phase==="ineligible"?text.ineligible:phase==="failed"?text.unavailable:phase==="limited"?text.limited:phase==="cancelled"?text.cancelled:phase==="applied"?text.applied:phase==="commitFailed"?text.commitFailed:phase==="ready"&&!rows.length?text.empty:row?.value.kind==="unset"?text.unset:row?.value.kind==="unsupported"?text.unsupported:row&&!canEdit?text.readOnly:"";
 };
 const renderSettled=()=>{const hadFocus=doc.activeElement===cancel;render();if(hadFocus)(rows.length?selector:inspectButton).focus();};
 const reset=(nextPhase:Phase="idle")=>{cancelActive();dropRetained();forkMode=false;eligible="";phase=nextPhase;rows=[];revision=undefined;selected="";draft="";draftLanguage=undefined;page=0;work="";};
 const update=(nextOwner: EarlierPropertyOwner | undefined,nextLanguage:Language|undefined,nextLocked:boolean)=>{
  if(disposed)return;
  if(nextOwner&&!idValid(nextOwner.product))nextOwner=undefined;
  if(!sameOwner(owner,nextOwner))reset();
  owner=nextOwner?{...nextOwner}:undefined;language=nextLanguage;locked=nextLocked;render();
 };
 const performInspect=()=>{
  if(disposed||!owner||!language||locked||busy())return;
  const captured={...owner},port=portFor(captured.session);reset();
  if(!port){phase="failed";render();return;}
  const controller=new AbortController(),token=++serial,requestId=token.toString();active=controller;phase="querying";render();
  const isCurrent=()=>!disposed&&serial===token&&sameOwner(owner,captured)&&!controller.signal.aborted;
  void Promise.resolve().then(()=>{if(!isCurrent())throw Error("Stale property request");return port.readProperties(captured.product,requestId,{signal:controller.signal,progress:({completed,total})=>{if(isCurrent()&&Number.isFinite(completed)&&Number.isFinite(total)&&completed>=0&&total>=0){work=completed+" / "+total;render();}}});}).then(async result=>{
   if(!isCurrent())return;
   if(!result||result.kind!=="properties"||result.requestId!==requestId||result.product!==captured.product||typeof result.revision!=="string"||!result.revision||result.truncated!==false){active=undefined;phase="failed";renderSettled();return;}
   const capturedRevision=result.revision;
   const copied=await copyValidRows(result.rows,maxRows,controller.signal,(completed,total)=>{if(isCurrent()){work=completed+" / "+total;render();}});
   if(!isCurrent())return;active=undefined;
   if(!copied){phase="failed";renderSettled();return;}
   rows=copied;revision=capturedRevision;phase="ready";selected=rows[0]?rowKey(rows[0]):"";draft=rowText(rows[0]);renderSettled();
  }).catch(error=>{if(isCurrent()){active=undefined;phase=error instanceof Error&&error.message==="ifc.properties.limit"?"limited":"failed";renderSettled();}});
 };
 const switchGuard=(origin:HTMLElement,commit:()=>void)=>{if(!owner||!language||locked||busy()||disposed)return;const captured={...owner},oldRows=rows,oldRevision=revision,oldSelected=selected,oldPage=page,oldSerial=serial,oldDraft=draft,oldDraftLanguage=draftLanguage,oldBad=number.validity.badInput;const fresh=()=>!disposed&&sameOwner(owner,captured)&&rows===oldRows&&revision===oldRevision&&selected===oldSelected&&page===oldPage&&serial===oldSerial&&draft===oldDraft&&draftLanguage===oldDraftLanguage&&number.validity.badInput===oldBad&&!locked&&!busy()&&origin.isConnected;if(draft!==rowText(currentRow())||oldBad)requestSwitch({origin,fresh,commit});else if(fresh())commit();};
 const inspect=()=>switchGuard(inspectButton,performInspect);
 const failurePhase=(error:unknown):Phase=>{
  const code=error instanceof Error?error.message:"";
  if(code==="ifc.type-label.stale")return "stale";if(code==="ifc.type-label.limit")return "limited";if(code.startsWith("ifc.type-label."))return "ineligible";
   return code==="ifc.label.capacity"||code==="ifc.label.limit"||code==="ifc.measure.limit"?"limited":code==="ifc.count.stale"||code==="ifc.measure.stale"||code==="ifc.scalar.stale"||code==="ifc.scalar.target-changed"||code==="ifc.label.stale"||code.endsWith(".stale-revision")?"stale":["ifc.count.input","ifc.count.range","ifc.text.length","ifc.text.unicode","ifc.text.exchange-length","ifc.scalar.input","ifc.scalar.range","ifc.scalar.type","ifc.label.input","ifc.label.payload","ifc.label.unicode","ifc.label.length","ifc.label.exchange-length","ifc.label.type"].includes(code)?"invalid":["ifc.count.unit","ifc.count.type","ifc.measure.shared","ifc.measure.owner","ifc.measure.relation","ifc.measure.occurrence","ifc.measure.unit","ifc.measure.project","ifc.measure.type","ifc.measure.declaration","ifc.measure.header","ifc.measure.source-range","ifc.label.shared","ifc.label.owner","ifc.label.relation","ifc.label.set","ifc.label.occurrence","ifc.label.identity"].includes(code)?"ineligible":"failed";
 };
 const checkType=()=>{const row=currentRow();if(disposed||!owner||!language||locked||busy()||!allowEditing||!row||!revision||!directType(row)||row.ownership.kind!=="type"||row.value.kind!=="label")return;const captured={...owner},expected=revision,key=rowKey(row),before=row.value.value,port=portFor(captured.session);if(!port)return;const tuple={type:row.ownership.type,set:row.set,property:row.property},controller=new AbortController(),token=++serial,requestId=token.toString();active=controller;eligible="";typeCount=undefined;phase="checking";render();const fresh=()=>!disposed&&serial===token&&sameOwner(owner,captured)&&!controller.signal.aborted&&selected===key&&revision===expected;void port.checkPrivateTypeLabel(expected,tuple,requestId,{signal:controller.signal,progress:({completed,total})=>{if(fresh()){work=completed+" / "+total;render()}}}).then(proof=>{if(!fresh())return;active=undefined;if(!proof||proof.kind!=="type-property-eligibility"||!proof.eligible||proof.revision!==expected||proof.requestId!==requestId||proof.type!==tuple.type||proof.set!==tuple.set||proof.property!==tuple.property||proof.value!==before||!Number.isSafeInteger(proof.occurrences)||proof.occurrences<0){phase="stale";renderSettled();return}typeCount=proof.occurrences;eligible=key;phase="ready";renderSettled()},error=>{if(fresh()){active=undefined;phase=failurePhase(error);eligible="";renderSettled()}})};
 const submitType=(event:Event)=>{event.preventDefault();const row=currentRow();if(disposed||!owner||!language||locked||busy()||!allowEditing||!revision||!row||!directType(row)||row.ownership.kind!=="type"||eligible!==rowKey(row)||typeCount===undefined)return;const captured={...owner},expected=revision,port=portFor(captured.session);if(!port)return;const edit={kind:"setPrivateTypeLabel" as const,type:row.ownership.type,set:row.set,property:row.property,value:draft},controller=new AbortController(),token=++serial;active=controller;phase="applying";render();const fresh=()=>!disposed&&serial===token&&sameOwner(owner,captured)&&!controller.signal.aborted;void port.editTypeLabelAtRevision(expected,edit,{signal:controller.signal}).then(change=>{if(!fresh())return;active=undefined;if(!change||change.kind!=="type-property"||change.id!==edit.property||change.type!==edit.type||change.set!==edit.set||change.property!==edit.property||change.value!==edit.value||!Number.isSafeInteger(change.slot)||change.slot<0){phase="failed";renderSettled();return}reset("applied");renderSettled();if(change.unchanged)return;try{onCommit({owner:captured,revision:expected,edit,change})}catch{phase="commitFailed";render()}},error=>{if(fresh()){active=undefined;phase=failurePhase(error);if(phase!=="invalid")eligible="";renderSettled()}})};
 const check=()=>{
  if(directType(currentRow())){checkType();return;}
  const row=currentRow();if(disposed||!owner||!language||locked||busy()||!allowEditing||!revision||!row||row.ownership.kind!=="occurrence"||(row.value.kind!=="label"&&!scalarType(row,!!owner&&!!portFor(owner.session)?.canEditReportedQuantity)))return;
  const captured={...owner},expected=revision,key=rowKey(row),valueBefore=rowText(row),kind=scalarType(row,!!owner&&!!portFor(owner.session)?.canEditReportedQuantity),scalarBefore=kind?parseScalarDraft(kind,valueBefore):null,port=portFor(captured.session);
  if(kind&&!scalarBefore){phase="invalid";render();return;}
  if(!port){phase="failed";render();return;}
  const tuple={product:captured.product,set:row.set,relation:row.ownership.relation,property:row.property},controller=new AbortController(),token=++serial,requestId=token.toString();active=controller;eligible="";phase="checking";render();
  const isCurrent=()=>!disposed&&serial===token&&sameOwner(owner,captured)&&!controller.signal.aborted&&selected===key&&revision===expected;
  void Promise.resolve().then(async()=>{if(!isCurrent())throw Error("ifc.label.stale");const control={signal:controller.signal,progress:(event:{completed:number;total:number})=>{if(isCurrent()){work=event.completed+" / "+event.total;render();}}};return kind?port.checkPrivateScalar(expected,tuple,requestId,kind,control):port.checkPrivateLabel(expected,tuple,requestId,control);}).then(async proof=>{
   if(!isCurrent())return;
   if(!proof||proof.eligible!==true||proof.revision!==expected||proof.requestId!==requestId||proof.product!==tuple.product||proof.set!==tuple.set||proof.relation!==tuple.relation||proof.property!==tuple.property||(kind?(proof.kind!=="property-scalar-eligibility"||!scalarBefore||!sameScalar(proof.value,scalarBefore)):(proof.kind!=="property-eligibility"||proof.value!==valueBefore))){active=undefined;phase="stale";renderSettled();return;}
   if(!kind&&port.heldLabel){
    dropRetained();const heldPort=port.heldLabel;
    try{const handle=await heldPort.capture(expected,tuple,{signal:controller.signal,progress:({completed,total})=>{if(isCurrent()){work=completed+" / "+total;render()}}});if(!isCurrent()){void Promise.resolve().then(()=>heldPort.discard(handle)).catch(()=>{});return}retained={handle,key,port:heldPort,rechecked:false}}
    catch{if(isCurrent()){active=undefined;eligible=key;phase="ready";renderSettled()}return}
   }
   if(!isCurrent())return;active=undefined;eligible=key;phase="ready";renderSettled();
  },error=>{if(isCurrent()){active=undefined;phase=failurePhase(error);if(phase!=="invalid")eligible="";renderSettled();}});
 };
 const revalidateScalar=()=>{
  const row=currentRow(),port=owner&&portFor(owner.session);
  if (!owner || !port || !row || row.ownership.kind!=="occurrence" || retainedScalarKey!==selected) return;
  const kind=scalarType(row,port.canEditReportedQuantity);
  const original=kind&&parseScalarDraft(kind,rowText(row));
  if (!kind || !original) return;
  const captured={...owner},key=selected,priorDraft=draft,hadFocus=doc.activeElement===revalidateButton;
  const tuple={product:captured.product,relation:row.ownership.relation,set:row.set,property:row.property};
  const controller=new AbortController(),token=++serial,requestId=token.toString();
  active=controller;
  phase="checking";
  retainedFailed=false;
  work="";
  render();
  const current=()=>!disposed&&serial===token&&sameOwner(owner,captured)&&!controller.signal.aborted&&
   retainedScalarKey===key&&selected===key&&currentRow()===row&&revision===undefined&&draft===priorDraft;
  const progress=(completed:number,total:number)=>{if(current()){work=completed+" / "+total;render();}};
  const control={signal:controller.signal,progress:({completed,total}:{completed:number;total:number})=>progress(completed,total)};
  const fail=()=>{
   if(!current())return;
   active=undefined;
   phase="stale";
   retainedFailed=true;
   renderSettled();
  };
  void (async()=>{
   const result=await port.readProperties(captured.product,requestId,control);
   if(!current())return;
   if(result?.kind!=="properties" || result.requestId!==requestId || result.product!==captured.product ||
    typeof result.revision!=="string" || !result.revision || result.truncated!==false) return fail();
   const refreshed=await copyValidRows(result.rows,maxRows,controller.signal,progress);
   if(!current())return;
   const index=refreshed?.findIndex(candidate=>rowKey(candidate)===key)??-1;
   if(!refreshed || index<0 || !sameScalarSource(row.value,refreshed[index]!.value)) return fail();
   const proof=await port.checkPrivateScalar(result.revision,tuple,requestId,kind,control);
   if(!current())return;
   if(proof?.kind!=="property-scalar-eligibility" || proof.eligible!==true || proof.revision!==result.revision ||
    proof.requestId!==requestId || proof.product!==tuple.product || proof.relation!==tuple.relation ||
    proof.set!==tuple.set || proof.property!==tuple.property || !sameScalar(original,proof.value)) return fail();
   active=undefined;
   rows=refreshed;
   page=Math.floor(index/pageSize);
   revision=proof.revision;
   eligible=key;
   phase="ready";
   renderSettled();
   if(hadFocus) (textField.hidden?(numberField.hidden?boolean:number):value).focus();
  })().catch(fail);
 };
 const revalidate=()=>{
  if(disposed||!owner||!language||locked||busy()||phase!=="stale"||revision!==undefined)return;
  if(retainedScalarKey===selected){revalidateScalar();return;}
  const held=retained,row=currentRow();
  if(!held||!row||row.value.kind!=="label"||held.key!==rowKey(row))return;
  const captured={...owner},key=selected,before=row.value.value,priorDraft=draft,hadFocus=doc.activeElement===revalidateButton,controller=new AbortController(),token=++serial;active=controller;phase="checking";retainedFailed=false;render();
  const current=()=>!disposed&&serial===token&&sameOwner(owner,captured)&&!controller.signal.aborted&&retained===held&&selected===key&&revision===undefined&&draft===priorDraft;
  void Promise.resolve().then(()=>held.port.recheck(held.handle,{signal:controller.signal,progress:({completed,total})=>{if(current()){work=completed+" / "+total;render()}}})).then(proof=>{
   if(!current())return;active=undefined;
   if(!proof||typeof proof.revision!=="string"||!proof.revision||proof.value!==before){retainedFailed=true;phase="stale";renderSettled();return}
   revision=proof.revision;eligible=key;held.rechecked=true;phase="ready";renderSettled();if(hadFocus&&!value.readOnly)value.focus();
  },()=>{if(current()){active=undefined;retainedFailed=true;phase="stale";renderSettled()}});
 };
 const submit=(event:Event)=>{
  if(directType(currentRow())){submitType(event);return;}
  if(!owner)return;event.preventDefault();const row=currentRow();if(disposed||!language||locked||busy()||!allowEditing||!row||eligible!==rowKey(row)||row.ownership.kind!=="occurrence"||(row.value.kind!=="label"&&!scalarType(row,!!owner&&!!portFor(owner.session)?.canEditReportedQuantity))||!revision)return;
  const captured={...owner},expected=revision,port=portFor(captured.session);if(!port){phase="failed";render();return;}
  const kind=scalarType(row,!!owner&&!!portFor(owner.session)?.canEditReportedQuantity),scalar=kind?parseScalarDraft(kind,draft,draftLanguage):null;
  if(kind&&!scalar){phase="invalid";render();return;}
  const tuple={product:captured.product,relation:row.ownership.relation,set:row.set,property:row.property};
  const edit:EarlierPropertyEdit=kind?{kind:"setPrivateScalar",...tuple,value:scalar!}:{kind:"setPrivateLabel",...tuple,value:draft};
  const controller=new AbortController(),token=++serial;active=controller;phase="applying";render();
  const isCurrent=()=>!disposed&&serial===token&&sameOwner(owner,captured)&&!controller.signal.aborted;
  void Promise.resolve().then(async()=>{if(!isCurrent())throw Error("Stale property edit");return edit.kind==="setPrivateScalar"?port.editPrivateScalarAtRevision(expected,edit,{signal:controller.signal}):retained?.rechecked&&retained.key===rowKey(row)?retained.port.apply(retained.handle,expected,tuple,edit.value,{signal:controller.signal}):port.editPropertyAtRevision(expected,edit,{signal:controller.signal});}).then(change=>{
   if(!isCurrent())return;active=undefined;
   if(!change||change.id!==edit.property||change.product!==edit.product||change.set!==edit.set||change.relation!==edit.relation||change.property!==edit.property||!Number.isSafeInteger(change.slot)||change.slot<0||(edit.kind==="setPrivateScalar"?(change.kind!=="property-scalar"||!sameScalar(change.value,edit.value)):(change.kind!=="property"||change.value!==edit.value))){phase="failed";renderSettled();return;}
   if(retained?.rechecked)retained=undefined;reset("applied");renderSettled();if(change.unchanged)return;try{onCommit({owner:captured,revision:expected,edit,change});}catch{phase="commitFailed";render();}
  },error=>{if(isCurrent()){active=undefined;phase=failurePhase(error);if(phase!=="invalid"){eligible="";if(retained?.rechecked){retained.rechecked=false;revision=undefined;retainedFailed=true;phase="stale"}else if(phase==="stale"&&retainedScalarKey===selected){revision=undefined;retainedFailed=true;}}renderSettled();}});
 };
 const fork=()=>{const row=currentRow();if(disposed||!owner||!language||locked||busy()||!revision||!row||row.ownership.kind!=="occurrence"||row.value.kind!=="scalar"||row.value.type!=="IFCIDENTIFIER")return;const port=portFor(owner.session);if(!port?.canForkIdentifier)return;if(!forkMode){forkMode=true;eligible="";render();value.focus();return;}const captured={...owner},expected=revision,key=rowKey(row),before=row.value.value,edit={kind:"forkIdentifier" as const,product:captured.product,relation:row.ownership.relation,set:row.set,property:row.property,value:draft};const focus=doc.activeElement===forkButton,controller=new AbortController(),token=++serial;active=controller;phase="applying";render();const isCurrent=()=>!disposed&&serial===token&&sameOwner(owner,captured)&&!controller.signal.aborted&&selected===key&&revision===expected;void port.forkIdentifierAtRevision(expected,edit,{signal:controller.signal}).then(change=>{if(!isCurrent()){if(focus&&sameOwner(owner,captured)&&doc.activeElement===doc.body&&!locked)inspectButton.focus();return;}active=undefined;if(!change||change.kind!=="fork-property"||change.direction!=="set"||change.product!==edit.product||change.relation!==edit.relation||change.set!==edit.set||change.property!==edit.property||change.before!==before||change.after!==edit.value||!change.unchanged&&(typeof change.newProperty!=="bigint"||change.newProperty<=0n)){phase="failed";renderSettled();return;}reset("applied");renderSettled();},error=>{if(isCurrent()){active=undefined;phase=failurePhase(error);const code=error instanceof Error?error.message:"";if(code==="ifc.fork.stale")phase="stale";else if(["ifc.fork.text","ifc.fork.input","ifc.fork.exchange-length"].includes(code))phase="invalid";else if(["ifc.fork.capacity","ifc.fork.members","ifc.fork.type","ifc.fork.modified-source"].includes(code))phase="ineligible";renderSettled();}});};
 const select=()=>{if(!owner)return;const target=selector.value;selector.value=selected;if(target===selected||!rows.some(row=>rowKey(row)===target))return;switchGuard(selector,()=>{dropRetained();forkMode=false;eligible="";selected=target;draft=rowText(currentRow());render();});};
 const input=()=>{if(!owner)return;draft=value.value;onDraftChange();};
 const numberInput=()=>{if(owner){draft=number.value;draftLanguage=language;onDraftChange();}};const booleanInput=()=>{if(owner){draft=boolean.value;onDraftChange();}};
 const changePage=(nextPage:number,origin:HTMLElement)=>{if(!owner||nextPage<0||nextPage*pageSize>=rows.length||nextPage===page)return;switchGuard(origin,()=>{dropRetained();forkMode=false;eligible="";page=nextPage;selected=rowKey(rows[page*pageSize]!);draft=rowText(currentRow());render();});};
 const previousPage=()=>changePage(page-1,previous);
 const nextPage=()=>changePage(page+1,next);
 const cancelOperation=()=>{
  if(!busy())return;
  const hadFocus=doc.activeElement===cancel;
  const rechecking=revision===undefined&&(!!retained||retainedScalarKey===selected);
  cancelActive();
  eligible="";
  phase=rechecking?"stale":"cancelled";
  retainedFailed=rechecking;
  render();
  if(hadFocus)(rechecking?revalidateButton:inspectButton).focus();
 };
 revalidateButton.addEventListener("click",revalidate);
 forkCancel.addEventListener("click",()=>{if(!forkMode||busy()||locked)return;forkMode=false;draft=rowText(currentRow());phase="ready";render();forkButton.focus()});forkButton.addEventListener("click",fork);checkButton.addEventListener("click",check);inspectButton.addEventListener("click",inspect);form.addEventListener("submit",submit);selector.addEventListener("change",select);value.addEventListener("input",input);number.addEventListener("input",numberInput);boolean.addEventListener("change",booleanInput);previous.addEventListener("click",previousPage);next.addEventListener("click",nextPage);cancel.addEventListener("click",cancelOperation);
 const dispose=()=>{if(disposed)return;disposed=true;reset();onDraftChange();inspectButton.removeEventListener("click",inspect);form.removeEventListener("submit",submit);selector.removeEventListener("change",select);value.removeEventListener("input",input);number.removeEventListener("input",numberInput);boolean.removeEventListener("change",booleanInput);previous.removeEventListener("click",previousPage);next.removeEventListener("click",nextPage);cancel.removeEventListener("click",cancelOperation);cancel.remove();revalidateButton.remove();checkButton.remove();typeNote.remove();forkButton.remove();forkCancel.remove();forkNote.remove();};
 const invalidate=()=>{if(!disposed){const focus=forkMode&&(doc.activeElement===forkButton||doc.activeElement===forkCancel||doc.activeElement===value);reset();render();if(focus)inspectButton.focus();}};
 const markStale=()=>{
  if(disposed||!rows.length)return;
  const row=currentRow(),port=owner&&portFor(owner.session);
  if(row?.ownership.kind==="occurrence"&&eligible===selected&&draft!==rowText(row)&&scalarType(row,!!port?.canEditReportedQuantity))retainedScalarKey=selected;
  cancelActive();if(retained)retained.rechecked=false;retainedFailed=false;revision=undefined;eligible="";typeCount=undefined;forkMode=false;phase="stale";render();
 };
 const hasDraft=()=>!!currentRow()&&(draft!==rowText(currentRow())||number.validity.badInput);
 const draftState=()=>[owner?.model,owner?.session,owner?.selection,owner?.product,selected,revision,draft,draftLanguage] as const;
 return {update,inspect,invalidate,markStale,dispose,hasDraft,draftState};
}
