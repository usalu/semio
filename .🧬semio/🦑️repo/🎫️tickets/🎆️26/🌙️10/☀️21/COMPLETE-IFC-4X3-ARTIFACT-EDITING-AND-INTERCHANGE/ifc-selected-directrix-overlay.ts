import {createHash} from 'node:crypto';
import {existsSync,readFileSync} from 'node:fs';
import {resolve} from 'node:path';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any'),prototype=resolve(root,'🧪️prototype');
export const files={app:resolve(prototype,'app.ts'),index:resolve(prototype,'index.html'),sampler:resolve(prototype,'open-indexed-curve.ts'),leaf:resolve(prototype,'swept-directrix.ts'),preview:resolve(prototype,'directrix-preview.ts')};
export const preimages=new Map([[files.app,'f1492012a5c53b43880b8b810d1b62d9d595dbcd214edf40f55a62c99ed5e37d'],[files.index,'bd27d400de835c64de5c810ea63d53922f799bf039e5b7cd066f35c02652281c']]);
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error('directrix anchor '+a);return s.replace(a,()=>b)};
export function appSource(s:string){
 s=replace(s,'import {inspectAxisLines,type AxisLine} from "./axis-preview.ts";','import {inspectAxisLines,type AxisLine} from "./axis-preview.ts";\nimport {inspectSelectedDirectrix} from "./directrix-preview.ts";');
 s=replace(s,'referenceAxes: "Show reference axes",','directrixPreview: "Preparing swept directrix", directrixToggle: "Show selected swept directrix", directrixInfo: "Shows the selected bar’s source centerline through surfaces; it is not editable geometry. Unavailable in section or type views.", directrixUnavailable: "The selected directrix cannot be displayed.", directrixStale: "The model or selection changed; try again.", referenceAxes: "Show reference axes",');
 s=replace(s,'referenceAxes: "Referenzachsen anzeigen",','directrixPreview: "Geführte Mittellinie wird vorbereitet", directrixToggle: "Gewählte geführte Mittellinie anzeigen", directrixInfo: "Zeigt die Quellmittellinie des gewählten Stabs durch Oberflächen; sie ist keine bearbeitbare Geometrie. In Schnitt- und Typansichten nicht verfügbar.", directrixUnavailable: "Die gewählte Mittellinie kann nicht angezeigt werden.", directrixStale: "Modell oder Auswahl wurde geändert; erneut versuchen.", referenceAxes: "Referenzachsen anzeigen",');
 s=replace(s,'type OperationKind = "opening" | "previewing"','type OperationKind = "directrixPreview" | "opening" | "previewing"');
 s=replace(s,'const axisToggle = element<HTMLButtonElement>("reference-axes");','const axisToggle = element<HTMLButtonElement>("reference-axes");\nconst directrixToggle = element<HTMLButtonElement>("swept-directrix");');
 s=replace(s,'let axisOn = false;','let axisOn = false;\nlet directrixOn = false;\nlet directrixCache: {owner:Model;source:ModelSource;edit:object;revision:number;selected:string;view:Preview;lines:[Point,Point][];bounds:MeshBounds}|undefined;\nfunction directrixVisible(owner:Model,view:Preview,cache:typeof directrixCache):boolean{return !!(directrixOn&&cache&&directrixCache===cache&&model===owner&&owner===cache.owner&&owner.source===cache.source&&editIdentity===cache.edit&&(owner.source.history?.revision??0)===cache.revision&&committedEntity===cache.selected&&placedPreview(owner)===view&&cache.view===view&&!owner.typePreview&&!activeSection(owner)&&!owner.visibility?.hidden.has(committedEntity)&&(!owner.isolation||owner.isolation.id===committedEntity));}');
 s=replace(s,'type FrameInput={axis:typeof axisCache;','type FrameInput={directrix:typeof directrixCache;axis:typeof axisCache;');
 const anchor='  if(axisCache&&(model!==axisCache.owner||model.source!==axisCache.source||editIdentity!==axisCache.edit)){const redraw=axisOn;axisCache=undefined;axisOn=false;if(redraw)scheduleDraw();}';
 s=replace(s,anchor,anchor+'\n  if(directrixCache&&(model!==directrixCache.owner||model.source!==directrixCache.source||editIdentity!==directrixCache.edit||(model.source.history?.revision??0)!==directrixCache.revision||committedEntity!==directrixCache.selected||placedPreview(model)!==directrixCache.view)){const redraw=directrixOn;directrixCache=undefined;directrixOn=false;if(redraw)scheduleDraw();}\n  directrixToggle.disabled=locked||opening||!model||model.source.edition!=="IFC4X3_ADD2"||selected?.typeName!=="IFCREINFORCINGBAR"||!!model.typePreview||!!activeSection(model)||!placedPreview(model)?.meshes.length||!!model.visibility?.hidden.has(committedEntity)||!!model.isolation&&model.isolation.id!==committedEntity;\n  directrixToggle.setAttribute("aria-pressed",String(directrixOn));');
 s=replace(s,'  axisToggle.textContent = text.referenceAxes;','  directrixToggle.textContent = text.directrixToggle;\n  element("swept-directrix-info").textContent = text.directrixInfo;\n  axisToggle.textContent = text.referenceAxes;');
 s=replace(s,'return{axis:axisOn&&!owner.typePreview','return{directrix:directrixVisible(owner,view,directrixCache)?directrixCache:undefined,axis:axisOn&&!owner.typePreview');
 s=replace(s,'a.axis===b.axis&&a.owner','a.directrix===b.directrix&&a.axis===b.axis&&a.owner');
 const publish='    if (measuring && view === (model?.typePreview?.view ?? placedPreview(model))) drawMeasurement(context, settings, projection.project, measured);';
 s=replace(s,publish,'    if(input.directrix&&directrixVisible(current,view,input.directrix)){context.save();try{context.strokeStyle="#00d8e8";context.lineWidth=2*pixelRatio;context.setLineDash([]);context.beginPath();for(const line of input.directrix.lines){const a=projection.project(line[0]),b=projection.project(line[1]);if(![...a,...b].every(Number.isFinite))continue;context.moveTo(a[0],a[1]);context.lineTo(b[0],b[1]);}context.stroke();}finally{context.restore();}}\n'+publish);
 s=replace(s,' const bounds = view.productBounds.get(id);',' const bounds = view.productBounds.get(id) ?? (directrixCache?.selected===id&&directrixVisible(current,view,directrixCache)?directrixCache.bounds:undefined);');
 s=replace(s,'surfaceEdgesToggle.onclick = () => {',`directrixToggle.onclick = () => {
 if(directrixToggle.disabled)return;
 if(directrixOn){directrixOn=false;updateControls();scheduleDraw();return;}
 const owner=model,selected=committedEntity;if(!owner||owner.source.edition!=="IFC4X3_ADD2"||!selected)return;
 const source=owner.source,edit=editIdentity,view=placedPreview(owner),revision=source.history?.revision??0,visibility=owner.visibility,isolation=owner.isolation,generation=pickGeneration;
 if(!view)return;
 const fresh=()=>model===owner&&owner.source===source&&editIdentity===edit&&committedEntity===selected&&entity.value===selected&&placedPreview(owner)===view&&owner.visibility===visibility&&owner.isolation===isolation&&pickGeneration===generation&&!owner.typePreview&&!activeSection(owner)&&(source.history?.revision??0)===revision;
 if(directrixCache&&fresh()&&directrixCache.owner===owner&&directrixCache.source===source&&directrixCache.edit===edit&&directrixCache.selected===selected&&directrixCache.view===view){directrixOn=true;updateControls();scheduleDraw();return;}
 void operate("directrixPreview",async control=>{
  const check=()=>{control.signal.throwIfAborted();if(!fresh())throw Error("directrix.stale");};
  try{check();const snapshot=source.history?await source.history.readSnapshot(editControl(control)):source.snapshot;check();const result=await inspectSelectedDirectrix(snapshot,BigInt(selected),control,check);check();directrixCache={owner,source,edit,revision,selected,view,lines:result.lines,bounds:result.bounds};directrixOn=true;updateControls();scheduleDraw();}
  catch(error){if(control.signal.aborted)throw error;if(error instanceof Error&&error.message==="directrix.stale")throw error;throw Error("directrix.unavailable");}
 });
};
surfaceEdgesToggle.onclick = () => {`);
 s=replace(s,'      else if(failure instanceof Error&&failure.message==="axis.unsupported")','      else if(failure instanceof Error&&failure.message==="directrix.stale")setStatus("directrixStale");\n      else if(failure instanceof Error&&failure.message==="directrix.unavailable")setStatus("directrixUnavailable");\n      else if(failure instanceof Error&&failure.message==="axis.unsupported")');
 return s;
}
export function indexSource(s:string){return replace(s,'<button type="button" id="reference-axes" aria-pressed="false" aria-describedby="reference-axes-info" disabled></button><span id="reference-axes-info"></span>','<button type="button" id="reference-axes" aria-pressed="false" aria-describedby="reference-axes-info" disabled></button><span id="reference-axes-info"></span>\n              <button type="button" id="swept-directrix" aria-pressed="false" aria-describedby="swept-directrix-info" disabled></button><span id="swept-directrix-info"></span>');}
const sourceDir=import.meta.dirname,sha=(value:string)=>createHash('sha256').update(value).digest('hex');
export const candidatePins=new Map([['ifc-open-indexed-curve.ts','69f685731a58bb349e727972551a84a1c257478a01eeb6e95ee86a12519853f1'],['ifc-swept-directrix-candidate.ts','820d1b76e7cae31a5a9f6fe7771cb41adf66609beeed722fd2882ec34bc94227'],['ifc-selected-directrix-preview.ts','37a3f62c1deca82ca83a490c135d94aa184b5a29f609ddb4f637471bbc96bde2']]);
export function updates(){
 const base=new Map([...preimages].map(([path,expected])=>{const s=readFileSync(path,'utf8');if(sha(s)!==expected)throw Error('directrix preimage '+path);return [path,s] as const;}));
 for(const path of [files.sampler,files.leaf,files.preview])if(existsSync(path))throw Error('directrix new target already exists '+path);
 const local=(name:string)=>{const s=readFileSync(resolve(sourceDir,name),'utf8');if(sha(s)!==candidatePins.get(name))throw Error('directrix candidate changed '+name);return s},prefix='../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/';
 const rewrite=(s:string)=>s.split(prefix).join('../').replaceAll('./ifc-open-indexed-curve.ts','./open-indexed-curve.ts').replaceAll('./ifc-swept-directrix-candidate.ts','./swept-directrix.ts');
 return new Map([[files.app,appSource(base.get(files.app)!)],[files.index,indexSource(base.get(files.index)!)],[files.sampler,local('ifc-open-indexed-curve.ts')],[files.leaf,rewrite(local('ifc-swept-directrix-candidate.ts'))],[files.preview,rewrite(local('ifc-selected-directrix-preview.ts'))]]);
}
