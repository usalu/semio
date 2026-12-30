import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
export const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const input=readFileSync(app,"utf8");
if(createHash("sha256").update(input).digest("hex")!=="0e7a383b3e131cad942a0a21d8bd2056663f0e1647270c4687dd75ea76fbe02a")throw Error("R166 app preimage changed");
export const panel=resolve(dirname(app),"earlier-property-panel.ts");
let p=readFileSync(panel,"utf8");
if(createHash("sha256").update(p).digest("hex")!=="80e587c5224ca0b9d62977c1eccf81f054ec77c43c9b25f6a832e5cc68ba5c01")throw Error("earlier panel preimage changed");
function replace(s:string,a:string,b:string):string{if(s.split(a).length!==2)throw Error("earlier property anchor: "+a.slice(0,100));return s.replace(a,b);}
p=replace(p,"export type EarlierPropertyCommit =","export type EarlierPropertySwitch = {origin:HTMLElement;fresh:()=>boolean;commit:()=>void};\nexport type EarlierPropertyCommit =");
p=replace(p,"maxRows: number, allowEditing = true) {","maxRows: number, allowEditing: boolean, requestSwitch:(intent:EarlierPropertySwitch)=>void) {");
p=replace(p," const inspect=()=>{\n  if(disposed||!owner||!language||locked||busy())return;"," const performInspect=()=>{\n  if(disposed||!owner||!language||locked||busy())return;");
p=replace(p," const failurePhase=(error:unknown):Phase=>{",` const switchGuard=(origin:HTMLElement,commit:()=>void)=>{if(!owner||!language||locked||busy()||disposed)return;const captured={...owner},oldRows=rows,oldRevision=revision,oldSelected=selected,oldPage=page,oldSerial=serial,oldDraft=draft,oldBad=number.validity.badInput;const fresh=()=>!disposed&&sameOwner(owner,captured)&&rows===oldRows&&revision===oldRevision&&selected===oldSelected&&page===oldPage&&serial===oldSerial&&draft===oldDraft&&number.validity.badInput===oldBad&&!locked&&!busy()&&origin.isConnected;if(draft!==rowText(currentRow())||oldBad)requestSwitch({origin,fresh,commit});else if(fresh())commit();};
 const inspect=()=>switchGuard(inspectButton,performInspect);
 const failurePhase=(error:unknown):Phase=>{`);
p=replace(p," const select=()=>{if(!owner)return;eligible=\"\";selected=selector.value;const row=currentRow();draft=rowText(row);render();};",` const select=()=>{if(!owner)return;const target=selector.value;selector.value=selected;if(target===selected||!rows.some(row=>rowKey(row)===target))return;switchGuard(selector,()=>{eligible="";selected=target;draft=rowText(currentRow());render();});};`);
p=replace(p," const previousPage=()=>{if(owner&&page>0){eligible=\"\";page--;selected=rows[page*pageSize]?rowKey(rows[page*pageSize]!):\"\";const row=currentRow();draft=rowText(row);render();}};\n const nextPage=()=>{if(owner&&(page+1)*pageSize<rows.length){eligible=\"\";page++;selected=rows[page*pageSize]?rowKey(rows[page*pageSize]!):\"\";const row=currentRow();draft=rowText(row);render();}};",` const changePage=(nextPage:number,origin:HTMLElement)=>{if(!owner||nextPage<0||nextPage*pageSize>=rows.length||nextPage===page)return;switchGuard(origin,()=>{eligible="";page=nextPage;selected=rowKey(rows[page*pageSize]!);draft=rowText(currentRow());render();});};
 const previousPage=()=>changePage(page-1,previous);
 const nextPage=()=>changePage(page+1,next);`);
p=replace(p,"reset(\"cancelled\");render();if(hadFocus)inspectButton.focus();","cancelActive();eligible=\"\";phase=\"cancelled\";render();if(hadFocus)inspectButton.focus();");
p=replace(p,"const hasDraft=()=>!!currentRow()&&draft!==rowText(currentRow());","const hasDraft=()=>!!currentRow()&&(draft!==rowText(currentRow())||number.validity.badInput);");
export function applyEarlierApp(input:string):string{let s=input;const rep=(a:string,b:string)=>{s=replace(s,a,b);};
rep("},()=>{},4096,true);","},()=>{},4096,true,requestEarlierPropertySwitch);");
rep("const intent=propertyIntent??fieldIntent??ordinaryIntent??diagnosticIntent;propertyIntent=undefined;","const intent=earlierIntent??propertyIntent??fieldIntent??ordinaryIntent??diagnosticIntent;earlierIntent=undefined;propertyIntent=undefined;");
rep("function settleSelectionIntent(accept:boolean):void {if(propertyIntent)","function settleSelectionIntent(accept:boolean):void {if(earlierIntent){settleEarlierIntent(accept);return;}if(propertyIntent)");
rep("function showDiagnostics(view = model?.typePreview?.view ?? placedPreview(model)): void {",`type EarlierSwitch=Parameters<typeof createEarlierPropertyPanel>[5] extends (intent:infer T)=>void?T:never;
type EarlierIntent={owner:Model;view:Preview|undefined;edit:object;selected:string;generation:number;draftEpoch:number;draft:DiagnosticDraftSnapshot;origin:HTMLElement;fresh:()=>boolean;commit:()=>void};
let earlierIntent:EarlierIntent|undefined;
function validEarlierIntent(i:EarlierIntent):boolean {const draft=captureDiagnosticDraft();return i.origin.isConnected&&model===i.owner&&(i.owner.typePreview?.view??placedPreview(i.owner))===i.view&&editIdentity===i.edit&&entity.value===i.selected&&committedEntity===i.selected&&pickGeneration===i.generation&&diagnosticDraftEpoch===i.draftEpoch&&!!draft&&sameDiagnosticDraft(i.draft,draft)&&!entity.disabled&&i.owner.source.edition!=="IFC4X3_ADD2"&&!replaceModel.open&&!draftChooser.open&&!recoveryPanel.isOpen()&&i.fresh();}
function settleEarlierIntent(accept:boolean):void {const i=earlierIntent;earlierIntent=undefined;if(diagnosticDialog.open)diagnosticDialog.close();if(!i)return;if(accept&&validEarlierIntent(i))i.commit();if(i.origin.isConnected)i.origin.focus();}
function requestEarlierPropertySwitch(intent:EarlierSwitch):void {++pickGeneration;const owner=model;if(!locale||!owner||diagnosticDialog.open)return;const draft=captureDiagnosticDraft();if(!draft){setStatus("propertyDraftLimit");return;}const i:EarlierIntent={owner,view:owner.typePreview?.view??placedPreview(owner),edit:editIdentity,selected:committedEntity,generation:pickGeneration,draftEpoch:diagnosticDraftEpoch,draft,...intent};if(!validEarlierIntent(i)){setStatus("findingStale");return;}earlierIntent=i;const text=labels[locale];diagnosticMessage.textContent=text.propertyDirty;diagnosticKeep.textContent=text.findingKeep;diagnosticDiscard.textContent=text.findingDiscard;diagnosticDialog.showModal();diagnosticKeep.focus();}
function showDiagnostics(view = model?.typePreview?.view ?? placedPreview(model)): void {`);
return s;}
export const updates=new Map([[app,applyEarlierApp(input)],[panel,p]]);
export function register(){plugin({name:"earlier-property-r165",setup(build){build.onLoad({filter:/(?:app|earlier-property-panel)[.]ts$/},args=>{const contents=updates.get(args.path);return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(args.path)};});}});}
