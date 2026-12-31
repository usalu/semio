/** 🧵 Adds an independent cancellable worker for a clean earlier-edition source. */
import assert from "node:assert/strict";
const replace=(s:string,before:string,after:string)=>{assert.equal(s.split(before).length,2,before);return s.replace(before,after)};
export function demandEdition(source:string):string{
 source=replace(source,'export type EditionRequest =','export type EditionRequest =\n  | {kind:"selected-source";edition:EarlierIfcEdition;source:Blob;product:bigint;revision:string;requestId:string}');
 source=replace(source,'export type EditionMessage =','export type EditionMessage =\n  | {kind:"selected-source";product:bigint;revision:string;requestId:string;preview:EditionPreview}');
 source=replace(source,'  #generation = 0;','  #generation = 0;\n  readonly #companions = new Set<()=>void>();');
 source=replace(source,'  get canUndo(): boolean', '  get canSelectedPreview():boolean {return !!this.#state && this.#edits.length===0;}\n  get canUndo(): boolean');
 source=replace(source,'  close(): void { this.#operations.cancelAll(); this.#closeWorker(); }','  close(): void { this.#operations.cancelAll(); for(const cancel of this.#companions)cancel();this.#closeWorker(); }');
 const method=`  /** 🎯 Project one clean-source occurrence without replacing the retained editor. */
  selectedPreview(product:bigint,requestId:string,control:IfcIoControl):Promise<EditionPreview>{
    if(typeof product!=="bigint"||product<=0n||product>18446744073709551615n||typeof requestId!=="string"||!requestId||requestId.length>128||!this.#state||this.#edits.length) return Promise.reject(Error("ifc.selected.unavailable"));
    const revision=this.#state.revision,generation=this.#generation,worker=new Worker(ifcWorkerUrl(),{type:"module"});
    return new Promise((resolve,reject)=>{
      let settled=false;const finish=(error?:unknown,preview?:EditionPreview)=>{if(settled)return;settled=true;control.signal?.removeEventListener("abort",cancel);this.#companions.delete(cancel);worker.terminate();if(error!==undefined)reject(error);else resolve(preview!)};
      const cancel=()=>finish(control.signal?.reason??Error("ifc.selected.cancelled"));
      this.#companions.add(cancel);if(control.signal?.aborted){cancel();return}control.signal?.addEventListener("abort",cancel,{once:true});
      worker.onmessage=({data}:MessageEvent<EditionMessage>)=>{if(data.kind==="progress"){try{control.progress?.(data)}catch(error){finish(error)}return}if(data.kind==="error"){finish(Error(data.message));return}if(data.kind!=="selected-source"||data.product!==product||data.revision!==revision||data.requestId!==requestId||this.#generation!==generation||this.#state?.revision!==revision||this.#edits.length){finish(Error("ifc.selected.stale"));return}finish(undefined,data.preview)};
      worker.onerror=event=>finish(Error(event.message||"ifc.selected.worker"));worker.onmessageerror=()=>finish(Error("ifc.selected.worker"));
      try{worker.postMessage({kind:"selected-source",edition:this.#edition,source:this.#original,product,revision,requestId} satisfies EditionRequest)}catch(error){finish(error)}
    });
  }
`;
 return replace(source,'  open(control: IfcIoControl): Promise<EditionPreview>',method+'  open(control: IfcIoControl): Promise<EditionPreview>');
}
export function demandApp(source:string):string{
 source=replace(source,'const focusSelection = element<HTMLButtonElement>("focus-selection");',`const focusSelection = element<HTMLButtonElement>("focus-selection");
const selectedPreviewButton=document.createElement("button");selectedPreviewButton.type="button";selectedPreviewButton.id="selected-preview";focusSelection.after(selectedPreviewButton);
const selectedPreviewStatus=document.createElement("span");selectedPreviewStatus.setAttribute("role","status");selectedPreviewStatus.setAttribute("aria-live","polite");selectedPreviewButton.after(selectedPreviewStatus);
const selectedPreviewBases=new WeakMap<Model,Preview>();`);
 source=replace(source,'  focusSelection.disabled = locked || opening || !model || !selectionBounds(model, entity.value);',`  selectedPreviewButton.textContent=locale==="de"?"Ausgewählten Körper laden":locale==="en"?"Load selected body":"";
  selectedPreviewButton.hidden=!model||model.source.edition==="IFC4X3_ADD2"||!model.placed.limited||model.productMeshes.has(committedEntity);
  selectedPreviewButton.disabled=locked||opening||!model||model.source.edition==="IFC4X3_ADD2"||!model.source.session.canSelectedPreview||!committedEntity||!!model.visibility||!!model.isolation||!!model.typePreview;
  if(!selectedPreviewButton.hidden&&model&&model.source.edition!=="IFC4X3_ADD2"&&!model.source.session.canSelectedPreview)selectedPreviewStatus.textContent=locale==="de"?"Für bearbeitete Modelle ist diese Vorschau derzeit nicht verfügbar.":"This preview is currently unavailable for edited models.";
  focusSelection.disabled = locked || opening || !model || !selectionBounds(model, entity.value);`);
 const handler=`selectedPreviewButton.onclick=()=>{void operate("previewing",async control=>{
 const owner=model,source=owner?.source,id=committedEntity,generation=pickGeneration,edit=editIdentity,view=owner?.placed;
 if(!owner||!source||source.edition==="IFC4X3_ADD2"||!view||!id||owner.productMeshes.has(id)||owner.visibility||owner.isolation||owner.typePreview)return;
 selectedPreviewStatus.textContent=locale==="de"?"Körper wird geladen …":"Loading body …";
 const fresh=()=>model===owner&&owner.source===source&&owner.placed===view&&committedEntity===id&&entity.value===id&&pickGeneration===generation&&editIdentity===edit&&!owner.visibility&&!owner.isolation&&!owner.typePreview;
 try{const result=await source.session.selectedPreview(BigInt(id),crypto.randomUUID(),control);control.signal.throwIfAborted();if(!fresh())throw Error("ifc.selected.stale");if(!result.meshes.length||result.meshes.some(mesh=>String(mesh.productId)!==id))throw Error("ifc.selected.invalid");
  const base=selectedPreviewBases.get(owner)??view,meshes=[...base.meshes,...result.meshes],framing=await frameModel(meshes,control),products=await productMeshes(meshes,control);control.signal.throwIfAborted();if(!fresh())throw Error("ifc.selected.stale");
  selectedPreviewBases.set(owner,base);owner.placed={...base,...framing,meshes,findings:[...base.findings,...result.findings]};owner.productMeshes=products;selectedPreviewStatus.textContent=locale==="de"?"Körper geladen.":"Body loaded.";modelStatus();scheduleDraw();
 }catch(error){selectedPreviewStatus.textContent=control.signal.aborted?(locale==="de"?"Laden abgebrochen.":"Loading cancelled."):(locale==="de"?"Körper konnte nicht geladen werden: ":"Could not load body: ")+(error instanceof Error?error.message:String(error));}
 });};
`;
 return replace(source,'entity.onchange = () =>',handler+'entity.onchange = () =>');
}
export function demandWorker(source:string):string{
 source=replace(source,'import {projectControlled as projectSourceOwned}', 'import {projectSelected,projectControlled as projectSourceOwned}');
 const branch=`    if(data.kind==="selected-source"){
      if(typeof data.product!=="bigint"||data.product<=0n||typeof data.requestId!=="string"||!data.requestId||data.requestId.length>128||typeof data.revision!=="string"||!data.revision)throw Error("ifc.selected.input");
      const source=await readIfcUtf8(data.source.stream(),data.source.size,{progress:event=>progress(event.phase,event.completed,event.total)});
      if(detectIfcEdition(source)!==data.edition)throw Error("ifc.selected.edition");
      const options={progress:(work:number,budget:number)=>{progress("edition-parse",work,budget);return true}};
      const report=({work,budget}:{work:number;budget:number})=>{progress("prototype-preview",work,budget);return "continue" as const};
      const scene=data.edition==="IFC4"?projectSelected(data.product,new Ifc4GeometryGraph(decodeIfc4(source,options)),undefined,report):projectSelected(data.product,new Ifc2x3GeometryGraph(decodeIfc2x3(source,options).document),undefined,report);
      if(scene.status!=="complete"||!scene.meshes.length)throw Error("ifc.selected."+(scene.issues[0]?.reason??scene.status));
      worker.postMessage({kind:"selected-source",product:data.product,revision:data.revision,requestId:data.requestId,preview:preview([],scene)});return;
    }
`;
 return replace(source,'    if (data.kind === "open") return await open(data);',branch+'    if (data.kind === "open") return await open(data);');
}
