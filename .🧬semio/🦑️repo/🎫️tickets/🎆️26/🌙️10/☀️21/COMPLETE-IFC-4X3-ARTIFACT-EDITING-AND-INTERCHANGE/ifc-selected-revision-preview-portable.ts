/** 🧾 Projects missing bodies from the acknowledged native IFC revision. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const app=join(directory,"app.ts"),html=join(directory,"index.html");
const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
const replace=(source:string,old:string,change:string)=>{
  assert.equal(source.split(old).length,2,old);
  return source.replace(old,()=>change);
};

export function applySelectedRevisionSession(source:string){
  source=replace(source,'| {kind:"selected-source";edition:EarlierIfcEdition;source:Blob;product:bigint;revision:string;requestId:string}', '| {kind:"selected-source";edition:EarlierIfcEdition;source:Blob;product:bigint;revision:string;requestId:string;replay?:EditionEdit[]}');
  source=replace(source,"return !!this.#state && this.#edits.length===0;","return !!this.#state;");
  source=replace(source,"/** 🎯 Project one clean-source occurrence without replacing the retained editor. */","/** 🎯 Project one occurrence from the acknowledged IFC revision in a separate worker. */");
  source=replace(source,'||!this.#state||this.#edits.length) return Promise.reject(Error("ifc.selected.unavailable"));','||!this.#state) return Promise.reject(Error("ifc.selected.unavailable"));');
  source=replace(source,'    const revision=this.#state.revision,generation=this.#generation,worker=new Worker(ifcWorkerUrl(),{type:"module"});',`    const revision=this.#state.revision,generation=this.#generation,editCount=this.#edits.length;
    const replay=this.#state.canUndo?this.draftCommands():undefined;
    const worker=new Worker(ifcWorkerUrl(),{type:"module"});`);
  source=replace(source,"this.#state?.revision!==revision||this.#edits.length){finish", "this.#state?.revision!==revision||this.#edits.length!==editCount){finish");
  return replace(source,"source:this.#original,product,revision,requestId} satisfies EditionRequest", "source:this.#original,product,revision,requestId,replay} satisfies EditionRequest");
}

export function applySelectedRevisionWorker(source:string){
  source=replace(source,`async function open(request: Extract<EditionRequest, { kind: "open" }>): Promise<void> {
  if (request.replay.length > 16_384) throw new Error("IFC edit history limit reached");
  const original = request.source;
  const source = await readIfcUtf8(original.stream(), original.size, { progress: event => progress(event.phase, event.completed, event.total) });`,`async function readSource(original:Blob){
  return readIfcUtf8(original.stream(),original.size,{progress:event=>progress(event.phase,event.completed,event.total)});
}

async function prepareEarlier(request:Extract<EditionRequest,{kind:"open"}>,source:string){
  if (request.replay.length > 16_384) throw new Error("IFC edit history limit reached");
  const original=request.source;`);
  source=replace(source,`  editor = opened;
  worker.postMessage({ kind: "opened", preview: scene && preview(entities, scene, fileName, metresPerUnit), state: state(opened.owner) });
}`,`  return {opened,preview:scene&&preview(entities,scene,fileName,metresPerUnit)};
}

async function open(request:Extract<EditionRequest,{kind:"open"}>){
  const prepared=await prepareEarlier(request,await readSource(request.source));
  editor=prepared.opened;
  worker.postMessage({kind:"opened",preview:prepared.preview,state:state(editor.owner)});
}

async function selectedSource(data:Extract<EditionRequest,{kind:"selected-source"}>){
  const original=await readSource(data.source);
  if(detectIfcEdition(original)!==data.edition)throw Error("ifc.selected.edition");
  if(!data.replay?.length)return original;
  const prepared=await prepareEarlier({kind:"open",edition:data.edition,source:data.source,preview:false,replay:data.replay},original);
  return readSource(await prepared.opened.export());
}`);
  return replace(source,`      if(typeof data.product!=="bigint"||data.product<=0n||typeof data.requestId!=="string"||!data.requestId||data.requestId.length>128||typeof data.revision!=="string"||!data.revision)throw Error("ifc.selected.input");
      const source=await readIfcUtf8(data.source.stream(),data.source.size,{progress:event=>progress(event.phase,event.completed,event.total)});
      if(detectIfcEdition(source)!==data.edition)throw Error("ifc.selected.edition");`,`      if(typeof data.product!=="bigint"||data.product<=0n||data.product>18446744073709551615n||typeof data.requestId!=="string"||!data.requestId||data.requestId.length>128||typeof data.revision!=="string"||!data.revision||(data.edition!=="IFC4"&&data.edition!=="IFC2X3")||!(data.source instanceof Blob)||(data.replay!==undefined&&(!Array.isArray(data.replay)||data.replay.length>16_384)))throw Error("ifc.selected.input");
      const source=await selectedSource(data);`);
}

export function applySelectedRevisionApp(source:string){
  source=replace(source,"const selectedPreviewBases=new WeakMap<Model,Preview>();",`const selectedPreviewBases=new WeakMap<Model,{base:Preview;product:string;edit:object}>();

function selectedBodyOutdated(owner:Model,id:string){
  const loaded=selectedPreviewBases.get(owner);
  return loaded?.product===id&&loaded.edit!==editIdentity;
}

function needsSelectedBody(owner:Model,id:string){
  return !owner.productMeshes.has(id)||selectedBodyOutdated(owner,id);
}`);
  source=replace(source,`  selectedPreviewButton.textContent=locale==="de"?"Ausgewählten Körper laden":locale==="en"?"Load selected body":"";
  selectedPreviewButton.hidden=!model||model.source.edition==="IFC4X3_ADD2"||!model.placed.limited||model.productMeshes.has(committedEntity);`,`  const reloadBody=!!model&&selectedBodyOutdated(model,committedEntity);
  selectedPreviewButton.textContent=locale==="de"?(reloadBody?"Ausgewählten Körper neu laden":"Ausgewählten Körper laden"):locale==="en"?(reloadBody?"Reload selected body":"Load selected body"):"";
  selectedPreviewButton.hidden=!model||model.source.edition==="IFC4X3_ADD2"||!model.placed.limited||!needsSelectedBody(model,committedEntity);`);
  source=replace(source,'  if(!selectedPreviewButton.hidden&&model&&model.source.edition!=="IFC4X3_ADD2"&&!model.source.session.canSelectedPreview)selectedPreviewStatus.textContent=locale==="de"?"Für bearbeitete Modelle ist diese Vorschau derzeit nicht verfügbar.":"This preview is currently unavailable for edited models.";',"");
  source=replace(source,"!view||!id||owner.productMeshes.has(id)||owner.visibility","!view||!id||!needsSelectedBody(owner,id)||owner.visibility");
  source=replace(source,"const base=selectedPreviewBases.get(owner)??view,meshes=", "const base=selectedPreviewBases.get(owner)?.base??view,meshes=");
  source=replace(source,"selectedPreviewBases.set(owner,base);","selectedPreviewBases.set(owner,{base,product:id,edit});");
  source=replace(source,"selectedPreviewButton.onclick=()=>{void operate(\"previewing\",async control=>{",`selectedPreviewButton.onclick=()=>{
 const origin=model,selected=committedEntity,restore=document.activeElement===selectedPreviewButton;
 let moved=false;
 const events=["pointerdown","keydown","focusin"] as const;
 const note=(event:Event)=>{if(event.isTrusted&&event.target!==selectedPreviewButton&&(event.type!=="focusin"||event.target!==document.body))moved=true;};
 if(restore)for(const type of events)document.addEventListener(type,note,true);
 void operate("previewing",async control=>{`);
  source=replace(source," });};\nentity.onchange",` }).finally(()=>{
  if(restore)for(const type of events)document.removeEventListener(type,note,true);
  if(!restore||moved||operation||model!==origin||committedEntity!==selected)return;
  const active=document.activeElement;
  if(active!==document.body&&active!==selectedPreviewButton)return;
  const target=selectedPreviewButton.hidden?focusSelection:selectedPreviewButton;
  if(!target.disabled)target.focus({preventScroll:true});
 });
};
entity.onchange`);
  return replace(source,
    'function showEditionEdit(current: Model, change: EditionChange, command: EditionEdit): void {\n  const previousEdit=editIdentity;',
    'function showEditionEdit(current: Model, change: EditionChange, command: EditionEdit): void {\n  const previousEdit=editIdentity;\n  if(model===current&&selectedPreviewBases.has(current))selectedPreviewStatus.textContent="";');
}

const updatesByName=[
  ["edition.ts","50574b45009c1afea2f20883a407d267b467153f864763aa4eaa252220865935",applySelectedRevisionSession],
  ["edition-worker.ts","f8f6e656b8b106ff2560884b78e2f5c3a103c11d8a6f8ba2fd4fd555ddcaaf2b",applySelectedRevisionWorker],
  ["app.ts","feaacea512442262c80cc41beadb526f93d5a306d223fe45ebde99fac097c2be",applySelectedRevisionApp],
] as const;
export const updates=new Map<string,string>();
export const plan=updatesByName.map(([name,expected,apply])=>{
  const file=join(directory,name),before=readFileSync(file,"utf8");
  assert.equal(digest(before),expected,name);
  const after=apply(before);
  updates.set(file,after);
  return {file:relative(process.cwd(),file).replaceAll("\\","/"),before:expected,after:digest(after),bytes:Buffer.byteLength(after)};
});
if(import.meta.main)await standaloneReleaseCommand({
  app,html,build:join(directory,"build.ts"),scope:"ifc-standalone-revision-selected-preview",updates,plan,planFile:"ifc-standalone-r8332-plan.json",
});
