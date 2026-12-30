export type EarlierPropertyOwner = Readonly<{model: object; session: object; selection: object; product: bigint}>;
export type EarlierPropertyValue = {kind: "label"; value: string} | {kind: "scalar"; type: string; value: string} | {kind: "unset"} | {kind: "unsupported"};
export type EarlierPropertyOwnership = {kind: "occurrence"; relation: bigint} | {kind: "type"; type: bigint; viaRelation?: bigint};
export type EarlierPropertyRow = Readonly<{ownership: EarlierPropertyOwnership; set: bigint; property: bigint; setName: string; name: string; value: EarlierPropertyValue; editable: boolean}>;
export type EarlierPropertyQuery = {kind: "properties"; requestId: string; revision: string; product: bigint; rows: readonly EarlierPropertyRow[]; truncated: boolean};
export type EarlierPropertyEdit = {kind: "setPrivateLabel"; product: bigint; relation: bigint; set: bigint; property: bigint; value: string};
export type EarlierPropertyChange = {kind: "property"; id: bigint; product: bigint; set: bigint; relation: bigint; property: bigint; slot: number; value: string};
export type EarlierPropertyControl = {signal: AbortSignal; progress?: (event: {phase: string; completed: number; total: number}) => void};
export interface EarlierPropertyPort {
 readProperties(product: bigint, requestId: string, control: EarlierPropertyControl): Promise<EarlierPropertyQuery>;
 editPropertyAtRevision(revision: string, edit: EarlierPropertyEdit, control: EarlierPropertyControl): Promise<EarlierPropertyChange>;
}
export type EarlierPropertyCommit = {owner: EarlierPropertyOwner; revision: string; edit: EarlierPropertyEdit; change: EarlierPropertyChange};
type Language = "en" | "de";
type Phase = "idle" | "querying" | "ready" | "applying" | "failed" | "limited" | "cancelled" | "applied" | "commitFailed";
const propertyLabels = {
 en: {inspect:"Inspect properties", cancel:"Cancel property operation", readOnly:"Read-only", unset:"Not set", unsupported:"Unsupported value", unavailable:"Properties unavailable", limited:"Property inspection limit reached", loading:"Inspecting properties", applying:"Applying property", cancelled:"Property operation cancelled", applied:"Property updated. Inspect again.", commitFailed:"Edit acknowledged; the view could not update.", empty:"No properties", previous:"Previous properties", next:"Next properties"},
 de: {inspect:"Eigenschaften untersuchen", cancel:"Eigenschaftsvorgang abbrechen", readOnly:"Schreibgeschützt", unset:"Nicht gesetzt", unsupported:"Nicht unterstützter Wert", unavailable:"Eigenschaften nicht verfügbar", limited:"Grenze für Eigenschaften erreicht", loading:"Eigenschaften werden untersucht", applying:"Eigenschaft wird angewendet", cancelled:"Eigenschaftsvorgang abgebrochen", applied:"Eigenschaft aktualisiert. Erneut untersuchen.", commitFailed:"Änderung bestätigt; die Ansicht konnte nicht aktualisiert werden.", empty:"Keine Eigenschaften", previous:"Vorherige Eigenschaften", next:"Nächste Eigenschaften"},
} as const;
const maxId = 18446744073709551615n, pageSize = 256;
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
export function createEarlierPropertyPanel(doc: Document, portFor: (session: object) => EarlierPropertyPort | undefined, onCommit: (commit: EarlierPropertyCommit) => void, maxRows: number, allowEditing = true) {
 if (!Number.isSafeInteger(maxRows) || maxRows < 1) throw Error("Invalid property row limit");
 const get = <T extends HTMLElement>(id: string): T => { const element = doc.getElementById(id); if (!element) throw Error("Missing property control #" + id); return element as T; };
 const group=get<HTMLElement>("property-edit"),inspectButton=get<HTMLButtonElement>("inspect-properties"),form=get<HTMLFormElement>("property-form"),selector=get<HTMLSelectElement>("property-selector"),value=get<HTMLTextAreaElement>("property-value"),apply=get<HTMLButtonElement>("property-apply"),status=get<HTMLElement>("property-status"),type=get<HTMLElement>("property-type"),pages=get<HTMLElement>("property-pages"),previous=get<HTMLButtonElement>("property-previous"),next=get<HTMLButtonElement>("property-next"),textField=get<HTMLElement>("property-text-field"),numberField=get<HTMLElement>("property-number-field"),booleanField=get<HTMLElement>("property-boolean-field");
 const cancel=doc.createElement("button");cancel.type="button";cancel.id="earlier-property-cancel";cancel.hidden=true;inspectButton.insertAdjacentElement("afterend",cancel);
 let owner: EarlierPropertyOwner | undefined,language: Language | undefined,locked=false,phase:Phase="idle",rows:EarlierPropertyRow[]=[],revision:string|undefined,selected="",draft="",page=0,work="",serial=0n,active:AbortController|undefined,disposed=false;
 const busy=()=>phase==="querying"||phase==="applying";
 const currentRow=()=>rows.find(row=>rowKey(row)===selected);
 const cancelActive=()=>{serial++;active?.abort();active=undefined;};
 const render=()=>{
  if(!owner){cancel.hidden=true;return;}
  const text=language && propertyLabels[language],pending=busy(),row=currentRow();
  group.hidden=!owner;inspectButton.disabled=!owner||!text||locked||pending;cancel.hidden=!pending;cancel.disabled=false;
  inspectButton.setAttribute("aria-busy",String(pending));
  if(text){inspectButton.textContent=text.inspect;cancel.textContent=text.cancel;previous.textContent=text.previous;next.textContent=text.next;}
  form.hidden=rows.length===0;selector.disabled=locked||pending||!text;pages.hidden=rows.length<=pageSize;
  previous.disabled=locked||pending||page===0;next.disabled=locked||pending||(page+1)*pageSize>=rows.length;
  const options=rows.slice(page*pageSize,(page+1)*pageSize).map(item=>{const option=doc.createElement("option");option.value=rowKey(item);option.textContent=(item.setName || "#"+item.set)+" · "+item.name+(item.editable&&allowEditing?"":text?" ("+text.readOnly+")":"");return option;});
  selector.replaceChildren(...options);if(selected)selector.value=selected;
  textField.hidden=!row;numberField.hidden=true;booleanField.hidden=true;value.value=draft;value.readOnly=locked||pending||!allowEditing||!row?.editable;apply.disabled=locked||pending||!allowEditing||!row?.editable||!revision||!text;type.textContent=row?.value.kind==="label"?"IfcLabel":row?.value.kind==="scalar"?row.value.type:"";
  status.textContent=!text?"":phase==="querying"?text.loading+(work?" · "+work:""):phase==="applying"?text.applying:phase==="failed"?text.unavailable:phase==="limited"?text.limited:phase==="cancelled"?text.cancelled:phase==="applied"?text.applied:phase==="commitFailed"?text.commitFailed:phase==="ready"&&!rows.length?text.empty:row?.value.kind==="unset"?text.unset:row?.value.kind==="unsupported"?text.unsupported:row&&(!row.editable||!allowEditing)?text.readOnly:"";
 };
 const renderSettled=()=>{const hadFocus=doc.activeElement===cancel;render();if(hadFocus)(rows.length?selector:inspectButton).focus();};
 const reset=(nextPhase:Phase="idle")=>{cancelActive();phase=nextPhase;rows=[];revision=undefined;selected="";draft="";page=0;work="";};
 const update=(nextOwner: EarlierPropertyOwner | undefined,nextLanguage:Language|undefined,nextLocked:boolean)=>{
  if(disposed)return;
  if(nextOwner&&!idValid(nextOwner.product))nextOwner=undefined;
  if(!sameOwner(owner,nextOwner))reset();
  owner=nextOwner?{...nextOwner}:undefined;language=nextLanguage;locked=nextLocked;render();
 };
 const inspect=()=>{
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
 const submit=(event:Event)=>{
  if(!owner)return;event.preventDefault();const row=currentRow();if(disposed||!language||locked||busy()||!allowEditing||!row?.editable||row.ownership.kind!=="occurrence"||row.value.kind!=="label"||!revision)return;
  const captured={...owner},expected=revision,port=portFor(captured.session);if(!port){phase="failed";render();return;}
  const edit:EarlierPropertyEdit={kind:"setPrivateLabel",product:captured.product,relation:row.ownership.relation,set:row.set,property:row.property,value:draft};
  const controller=new AbortController(),token=++serial;active=controller;phase="applying";render();
  const isCurrent=()=>!disposed&&serial===token&&sameOwner(owner,captured)&&!controller.signal.aborted;
  void Promise.resolve().then(()=>{if(!isCurrent())throw Error("Stale property edit");return port.editPropertyAtRevision(expected,edit,{signal:controller.signal});}).then(change=>{
   if(!isCurrent())return;active=undefined;
   if(!change||change.kind!=="property"||change.id!==edit.property||change.product!==edit.product||change.set!==edit.set||change.relation!==edit.relation||change.property!==edit.property||change.value!==edit.value||!Number.isSafeInteger(change.slot)||change.slot<0){phase="failed";renderSettled();return;}
   reset("applied");renderSettled();try{onCommit({owner:captured,revision:expected,edit,change});}catch{phase="commitFailed";render();}
  },()=>{if(isCurrent()){active=undefined;phase="failed";renderSettled();}});
 };
 const select=()=>{if(!owner)return;selected=selector.value;const row=currentRow();draft=rowText(row);render();};
 const input=()=>{if(!owner)return;draft=value.value;};
 const previousPage=()=>{if(owner&&page>0){page--;selected=rows[page*pageSize]?rowKey(rows[page*pageSize]!):"";const row=currentRow();draft=rowText(row);render();}};
 const nextPage=()=>{if(owner&&(page+1)*pageSize<rows.length){page++;selected=rows[page*pageSize]?rowKey(rows[page*pageSize]!):"";const row=currentRow();draft=rowText(row);render();}};
 const cancelOperation=()=>{if(busy()){const hadFocus=doc.activeElement===cancel;reset("cancelled");render();if(hadFocus)inspectButton.focus();}};
 inspectButton.addEventListener("click",inspect);form.addEventListener("submit",submit);selector.addEventListener("change",select);value.addEventListener("input",input);previous.addEventListener("click",previousPage);next.addEventListener("click",nextPage);cancel.addEventListener("click",cancelOperation);
 const dispose=()=>{if(disposed)return;disposed=true;cancelActive();inspectButton.removeEventListener("click",inspect);form.removeEventListener("submit",submit);selector.removeEventListener("change",select);value.removeEventListener("input",input);previous.removeEventListener("click",previousPage);next.removeEventListener("click",nextPage);cancel.removeEventListener("click",cancelOperation);cancel.remove();};
 const invalidate=()=>{if(!disposed){reset();render();}};
 return {update,inspect,invalidate,dispose};
}
