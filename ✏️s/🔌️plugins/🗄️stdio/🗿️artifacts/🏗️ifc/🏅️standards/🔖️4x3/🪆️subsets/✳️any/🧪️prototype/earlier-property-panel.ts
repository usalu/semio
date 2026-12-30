import {parseScalarDraft,type EarlierScalarValue} from "./earlier-property-scalar-ui.ts";
export type EarlierPropertyOwner = Readonly<{model: object; session: object; selection: object; product: bigint}>;
export type EarlierPropertyValue = {kind: "label"; value: string} | {kind: "scalar"; type: string; value: string} | {kind: "unset"} | {kind: "unsupported"};
export type EarlierPropertyOwnership = {kind: "occurrence"; relation: bigint} | {kind: "type"; type: bigint; viaRelation?: bigint};
export type EarlierPropertyRow = Readonly<{ownership: EarlierPropertyOwnership; set: bigint; property: bigint; setName: string; name: string; value: EarlierPropertyValue; editable: boolean}>;
export type EarlierPropertyQuery = {kind: "properties"; requestId: string; revision: string; product: bigint; rows: readonly EarlierPropertyRow[]; truncated: boolean};
export type EarlierPropertyEdit = {kind: "setPrivateLabel"; product: bigint; relation: bigint; set: bigint; property: bigint; value: string}|{kind:"setPrivateScalar";product:bigint;relation:bigint;set:bigint;property:bigint;value:EarlierScalarValue};
export type EarlierPropertyChange = {kind: "property"; id: bigint; product: bigint; set: bigint; relation: bigint; property: bigint; slot: number; value: string}|{kind:"property-scalar";id:bigint;product:bigint;set:bigint;relation:bigint;property:bigint;slot:number;value:EarlierScalarValue};
export type EarlierPropertyControl = {signal: AbortSignal; progress?: (event: {phase: string; completed: number; total: number}) => void};
export interface EarlierPropertyPort {
 readProperties(product: bigint, requestId: string, control: EarlierPropertyControl): Promise<EarlierPropertyQuery>;
 checkPrivateLabel(revision:string, tuple:{product:bigint;set:bigint;relation:bigint;property:bigint}, requestId:string, control:EarlierPropertyControl):Promise<{kind:"property-eligibility";revision:string;requestId:string;product:bigint;set:bigint;relation:bigint;property:bigint;value:string;eligible:true}>;
 checkPrivateScalar(revision:string,tuple:{product:bigint;set:bigint;relation:bigint;property:bigint},requestId:string,type:"IFCBOOLEAN"|"IFCINTEGER"|"IFCTEXT",control:EarlierPropertyControl):Promise<{kind:"property-scalar-eligibility";revision:string;requestId:string;product:bigint;set:bigint;relation:bigint;property:bigint;value:EarlierScalarValue;eligible:true}>;
 editPropertyAtRevision(revision:string,edit:Extract<EarlierPropertyEdit,{kind:"setPrivateLabel"}>,control:EarlierPropertyControl):Promise<Extract<EarlierPropertyChange,{kind:"property"}>>;
 editPrivateScalarAtRevision(revision:string,edit:Extract<EarlierPropertyEdit,{kind:"setPrivateScalar"}>,control:EarlierPropertyControl):Promise<Extract<EarlierPropertyChange,{kind:"property-scalar"}>>;
}
export type EarlierPropertySwitch = {origin:HTMLElement;fresh:()=>boolean;commit:()=>void};
export type EarlierPropertyCommit = {owner: EarlierPropertyOwner; revision: string; edit: EarlierPropertyEdit; change: EarlierPropertyChange};
type Language = "en" | "de";
type Phase = "idle" | "querying" | "ready" | "applying" | "failed" | "limited" | "checking" | "stale" | "invalid" | "ineligible" | "cancelled" | "applied" | "commitFailed";
const propertyLabels = {
 en: {inspect:"Inspect properties", check:"Check editing", checking:"Checking edit eligibility", ineligible:"This property cannot be edited.", stale:"Selection or revision changed. Inspect again.", invalid:"The value is invalid or too long.", cancel:"Cancel property operation", readOnly:"Read-only", unset:"Not set", unsupported:"Unsupported value", unavailable:"Properties unavailable", limited:"Property operation limit reached", loading:"Inspecting properties", applying:"Applying property", cancelled:"Property operation cancelled", applied:"Property updated. Inspect again.", commitFailed:"Edit acknowledged; the view could not update.", empty:"No properties", previous:"Previous properties", next:"Next properties"},
 de: {inspect:"Eigenschaften untersuchen", check:"Bearbeitung prüfen", checking:"Bearbeitbarkeit wird geprüft", ineligible:"Diese Eigenschaft kann nicht bearbeitet werden.", stale:"Auswahl oder Version geändert. Erneut prüfen.", invalid:"Der Wert ist ungültig oder zu lang.", cancel:"Eigenschaftsvorgang abbrechen", readOnly:"Schreibgeschützt", unset:"Nicht gesetzt", unsupported:"Nicht unterstützter Wert", unavailable:"Eigenschaften nicht verfügbar", limited:"Grenze für Eigenschaften erreicht", loading:"Eigenschaften werden untersucht", applying:"Eigenschaft wird angewendet", cancelled:"Eigenschaftsvorgang abgebrochen", applied:"Eigenschaft aktualisiert. Erneut untersuchen.", commitFailed:"Änderung bestätigt; die Ansicht konnte nicht aktualisiert werden.", empty:"Keine Eigenschaften", previous:"Vorherige Eigenschaften", next:"Nächste Eigenschaften"},
} as const;
const maxId = 18446744073709551615n, pageSize = 256;
const scalarType=(row:EarlierPropertyRow|undefined):"IFCBOOLEAN"|"IFCINTEGER"|"IFCTEXT"|undefined=>row?.value.kind==="scalar"&&(row.value.type==="IFCBOOLEAN"||row.value.type==="IFCINTEGER"||row.value.type==="IFCTEXT")?row.value.type:undefined;
const sameScalar=(a:EarlierScalarValue,b:EarlierScalarValue)=>a.kind===b.kind&&a.value===b.value;
const idValid = (id: unknown): id is bigint => typeof id === "bigint" && id > 0n && id <= maxId;
const rowKey = (row: EarlierPropertyRow) => row.ownership.kind === "occurrence" ? `o:${row.ownership.relation}:${row.set}:${row.property}` : `t:${row.ownership.type}:${row.ownership.viaRelation ?? ""}:${row.set}:${row.property}`;
const rowText = (row: EarlierPropertyRow | undefined) => row?.value.kind === "label" || row?.value.kind === "scalar" ? row.value.value : "";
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
 const checkButton=doc.createElement("button");checkButton.type="button";checkButton.id="earlier-property-check";checkButton.hidden=true;inspectButton.insertAdjacentElement("afterend",checkButton);
 let eligible="";
 let owner: EarlierPropertyOwner | undefined,language: Language | undefined,locked=false,phase:Phase="idle",rows:EarlierPropertyRow[]=[],revision:string|undefined,selected="",draft="",page=0,work="",serial=0n,active:AbortController|undefined,disposed=false;
 const busy=()=>phase==="querying"||phase==="applying"||phase==="checking";
 const currentRow=()=>rows.find(row=>rowKey(row)===selected);
 const cancelActive=()=>{serial++;active?.abort();active=undefined;};
 let renderedOptions: {rows:typeof rows;page:number;language:Language|undefined;eligible:string}|undefined;
 const render=()=>{
  onDraftChange();
  if(!owner){renderedOptions=undefined;cancel.hidden=true;checkButton.hidden=true;return;}
  const text=language && propertyLabels[language],pending=busy(),row=currentRow(),canEdit=!!row&&allowEditing&&eligible===rowKey(row);
  group.hidden=!owner;inspectButton.disabled=!owner||!text||locked||pending;cancel.hidden=!pending;cancel.disabled=false;
  inspectButton.setAttribute("aria-busy",String(pending));
  checkButton.hidden=!allowEditing||!row||row.ownership.kind!=="occurrence"||(row.value.kind!=="label"&&!scalarType(row));checkButton.disabled=locked||pending||!revision||!text;if(text)checkButton.textContent=text.check;
  if(text){inspectButton.textContent=text.inspect;cancel.textContent=text.cancel;previous.textContent=text.previous;next.textContent=text.next;}
  form.hidden=rows.length===0;selector.disabled=locked||pending||!text;pages.hidden=rows.length<=pageSize;
  previous.disabled=locked||pending||page===0;next.disabled=locked||pending||(page+1)*pageSize>=rows.length;
  if(renderedOptions?.rows!==rows||renderedOptions.page!==page||renderedOptions.language!==language||renderedOptions.eligible!==eligible){
   const options=rows.slice(page*pageSize,(page+1)*pageSize).map(item=>{
    const option=doc.createElement("option"),key=rowKey(item);
    option.value=key;
    option.textContent=(item.setName||"#"+item.set)+" · "+item.name+(eligible===key&&allowEditing?"":text?" ("+text.readOnly+")":"");
    return option;
   });
   selector.replaceChildren(...options);
   renderedOptions={rows,page,language,eligible};
  }
  if(selected&&selector.value!==selected)selector.value=selected;
  const kind=scalarType(row);textField.hidden=!row||!!kind&&kind!=="IFCTEXT";numberField.hidden=kind!=="IFCINTEGER";booleanField.hidden=kind!=="IFCBOOLEAN";value.value=draft;number.value=draft;boolean.value=draft;number.inputMode="numeric";value.readOnly=locked||pending||!canEdit;number.readOnly=locked||pending||!canEdit;boolean.disabled=locked||pending||!canEdit;apply.disabled=locked||pending||!canEdit||!revision||!text;type.textContent=row?.value.kind==="label"?"IfcLabel":row?.value.kind==="scalar"?row.value.type:"";
  status.textContent=!text?"":phase==="querying"?text.loading+(work?" · "+work:""):phase==="checking"?text.checking+(work?" · "+work:""):phase==="applying"?text.applying:phase==="stale"?text.stale:phase==="invalid"?text.invalid:phase==="ineligible"?text.ineligible:phase==="failed"?text.unavailable:phase==="limited"?text.limited:phase==="cancelled"?text.cancelled:phase==="applied"?text.applied:phase==="commitFailed"?text.commitFailed:phase==="ready"&&!rows.length?text.empty:row?.value.kind==="unset"?text.unset:row?.value.kind==="unsupported"?text.unsupported:row&&!canEdit?text.readOnly:"";
 };
 const renderSettled=()=>{const hadFocus=doc.activeElement===cancel;render();if(hadFocus)(rows.length?selector:inspectButton).focus();};
 const reset=(nextPhase:Phase="idle")=>{cancelActive();eligible="";phase=nextPhase;rows=[];revision=undefined;selected="";draft="";page=0;work="";};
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
 const switchGuard=(origin:HTMLElement,commit:()=>void)=>{if(!owner||!language||locked||busy()||disposed)return;const captured={...owner},oldRows=rows,oldRevision=revision,oldSelected=selected,oldPage=page,oldSerial=serial,oldDraft=draft,oldBad=number.validity.badInput;const fresh=()=>!disposed&&sameOwner(owner,captured)&&rows===oldRows&&revision===oldRevision&&selected===oldSelected&&page===oldPage&&serial===oldSerial&&draft===oldDraft&&number.validity.badInput===oldBad&&!locked&&!busy()&&origin.isConnected;if(draft!==rowText(currentRow())||oldBad)requestSwitch({origin,fresh,commit});else if(fresh())commit();};
 const inspect=()=>switchGuard(inspectButton,performInspect);
 const failurePhase=(error:unknown):Phase=>{
  const code=error instanceof Error?error.message:"";
  return code==="ifc.label.capacity"||code==="ifc.label.limit"?"limited":code==="ifc.scalar.stale"||code==="ifc.scalar.target-changed"||code==="ifc.label.stale"||code.endsWith(".stale-revision")?"stale":["ifc.text.length","ifc.text.unicode","ifc.text.exchange-length","ifc.scalar.input","ifc.scalar.range","ifc.scalar.type","ifc.label.input","ifc.label.payload","ifc.label.unicode","ifc.label.length","ifc.label.exchange-length","ifc.label.type"].includes(code)?"invalid":["ifc.label.shared","ifc.label.owner","ifc.label.relation","ifc.label.set","ifc.label.occurrence","ifc.label.identity"].includes(code)?"ineligible":"failed";
 };
 const check=()=>{
  const row=currentRow();if(disposed||!owner||!language||locked||busy()||!allowEditing||!revision||!row||row.ownership.kind!=="occurrence"||(row.value.kind!=="label"&&!scalarType(row)))return;
  const captured={...owner},expected=revision,key=rowKey(row),valueBefore=row.value.kind==="label"||row.value.kind==="scalar"?row.value.value:"",kind=scalarType(row),scalarBefore=kind?parseScalarDraft(kind,valueBefore):null,port=portFor(captured.session);
  if(kind&&!scalarBefore){phase="invalid";render();return;}
  if(!port){phase="failed";render();return;}
  const tuple={product:captured.product,set:row.set,relation:row.ownership.relation,property:row.property},controller=new AbortController(),token=++serial,requestId=token.toString();active=controller;eligible="";phase="checking";render();
  const isCurrent=()=>!disposed&&serial===token&&sameOwner(owner,captured)&&!controller.signal.aborted&&selected===key&&revision===expected;
  void Promise.resolve().then(async()=>{if(!isCurrent())throw Error("ifc.label.stale");const control={signal:controller.signal,progress:(event:{completed:number;total:number})=>{if(isCurrent()){work=event.completed+" / "+event.total;render();}}};return kind?port.checkPrivateScalar(expected,tuple,requestId,kind,control):port.checkPrivateLabel(expected,tuple,requestId,control);}).then(proof=>{
   if(!isCurrent())return;active=undefined;
   if(!proof||proof.eligible!==true||proof.revision!==expected||proof.requestId!==requestId||proof.product!==tuple.product||proof.set!==tuple.set||proof.relation!==tuple.relation||proof.property!==tuple.property||(kind?(proof.kind!=="property-scalar-eligibility"||!scalarBefore||!sameScalar(proof.value,scalarBefore)):(proof.kind!=="property-eligibility"||proof.value!==valueBefore))){phase="stale";renderSettled();return;}
   eligible=key;phase="ready";renderSettled();
  },error=>{if(isCurrent()){active=undefined;phase=failurePhase(error);if(phase!=="invalid")eligible="";renderSettled();}});
 };
 const submit=(event:Event)=>{
  if(!owner)return;event.preventDefault();const row=currentRow();if(disposed||!language||locked||busy()||!allowEditing||!row||eligible!==rowKey(row)||row.ownership.kind!=="occurrence"||(row.value.kind!=="label"&&!scalarType(row))||!revision)return;
  const captured={...owner},expected=revision,port=portFor(captured.session);if(!port){phase="failed";render();return;}
  const kind=scalarType(row),scalar=kind?parseScalarDraft(kind,draft):null;
  if(kind&&!scalar){phase="invalid";render();return;}
  const tuple={product:captured.product,relation:row.ownership.relation,set:row.set,property:row.property};
  const edit:EarlierPropertyEdit=kind?{kind:"setPrivateScalar",...tuple,value:scalar!}:{kind:"setPrivateLabel",...tuple,value:draft};
  const controller=new AbortController(),token=++serial;active=controller;phase="applying";render();
  const isCurrent=()=>!disposed&&serial===token&&sameOwner(owner,captured)&&!controller.signal.aborted;
  void Promise.resolve().then(async()=>{if(!isCurrent())throw Error("Stale property edit");return edit.kind==="setPrivateScalar"?port.editPrivateScalarAtRevision(expected,edit,{signal:controller.signal}):port.editPropertyAtRevision(expected,edit,{signal:controller.signal});}).then(change=>{
   if(!isCurrent())return;active=undefined;
   if(!change||change.id!==edit.property||change.product!==edit.product||change.set!==edit.set||change.relation!==edit.relation||change.property!==edit.property||!Number.isSafeInteger(change.slot)||change.slot<0||(edit.kind==="setPrivateScalar"?(change.kind!=="property-scalar"||!sameScalar(change.value,edit.value)):(change.kind!=="property"||change.value!==edit.value))){phase="failed";renderSettled();return;}
   reset("applied");renderSettled();try{onCommit({owner:captured,revision:expected,edit,change});}catch{phase="commitFailed";render();}
  },error=>{if(isCurrent()){active=undefined;phase=failurePhase(error);if(phase!=="invalid")eligible="";renderSettled();}});
 };
 const select=()=>{if(!owner)return;const target=selector.value;selector.value=selected;if(target===selected||!rows.some(row=>rowKey(row)===target))return;switchGuard(selector,()=>{eligible="";selected=target;draft=rowText(currentRow());render();});};
 const input=()=>{if(!owner)return;draft=value.value;onDraftChange();};
 const numberInput=()=>{if(owner){draft=number.value;onDraftChange();}};const booleanInput=()=>{if(owner){draft=boolean.value;onDraftChange();}};
 const changePage=(nextPage:number,origin:HTMLElement)=>{if(!owner||nextPage<0||nextPage*pageSize>=rows.length||nextPage===page)return;switchGuard(origin,()=>{eligible="";page=nextPage;selected=rowKey(rows[page*pageSize]!);draft=rowText(currentRow());render();});};
 const previousPage=()=>changePage(page-1,previous);
 const nextPage=()=>changePage(page+1,next);
 const cancelOperation=()=>{if(busy()){const hadFocus=doc.activeElement===cancel;cancelActive();eligible="";phase="cancelled";render();if(hadFocus)inspectButton.focus();}};
 checkButton.addEventListener("click",check);inspectButton.addEventListener("click",inspect);form.addEventListener("submit",submit);selector.addEventListener("change",select);value.addEventListener("input",input);number.addEventListener("input",numberInput);boolean.addEventListener("change",booleanInput);previous.addEventListener("click",previousPage);next.addEventListener("click",nextPage);cancel.addEventListener("click",cancelOperation);
 const dispose=()=>{if(disposed)return;disposed=true;reset();onDraftChange();inspectButton.removeEventListener("click",inspect);form.removeEventListener("submit",submit);selector.removeEventListener("change",select);value.removeEventListener("input",input);number.removeEventListener("input",numberInput);boolean.removeEventListener("change",booleanInput);previous.removeEventListener("click",previousPage);next.removeEventListener("click",nextPage);cancel.removeEventListener("click",cancelOperation);cancel.remove();checkButton.remove();};
 const invalidate=()=>{if(!disposed){reset();render();}};
 const hasDraft=()=>!!currentRow()&&(draft!==rowText(currentRow())||number.validity.badInput);
 const draftState=()=>[owner?.model,owner?.session,owner?.selection,owner?.product,selected,revision,draft] as const;
 return {update,inspect,invalidate,dispose,hasDraft,draftState};
}
