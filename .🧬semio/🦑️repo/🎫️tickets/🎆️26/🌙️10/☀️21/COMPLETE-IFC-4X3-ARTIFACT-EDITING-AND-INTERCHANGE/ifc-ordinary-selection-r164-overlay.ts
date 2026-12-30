import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
export const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
let source=readFileSync(app,"utf8");
if(createHash("sha256").update(source).digest("hex")!=="62cda4d2fed1f004db292c0a4449546d90e0395dce94cef105af8368f8951c0d")throw Error("R164 app preimage changed");
function rep(a:string,b:string){if(source.split(a).length!==2)throw Error("ordinary selection anchor: "+a.slice(0,100));source=source.replace(a,b);}
rep("const dirtySelectionForms = new Set<HTMLFormElement>();","let committedEntity = \"\";\nconst dirtySelectionForms = new Set<HTMLFormElement>();");
rep("function readEntity(resetField = false, preferredProperty?: string): void {\n  if (!locale) return;","function readEntity(resetField = false, preferredProperty?: string): void {\n  if (!locale) return;\n  committedEntity = entity.value;");
rep("function showEntityPage(selected = entity.value): void {","function showEntityPage(selected = committedEntity || entity.value): void {");
rep("dirtySelectionForms.clear();showEntityPage(intent.target);entity.dispatchEvent(new Event(\"change\"));entity.focus();","commitSelection(intent.target);entity.focus();");
rep("diagnosticKeep.onclick=()=>settleDiagnosticIntent(false);diagnosticDiscard.onclick=()=>settleDiagnosticIntent(true);diagnosticDialog.oncancel=event=>{event.preventDefault();settleDiagnosticIntent(false);};diagnosticDialog.onclose=()=>{if(diagnosticDialog.open)return;const intent=diagnosticIntent;diagnosticIntent=undefined;if(intent?.origin.isConnected)intent.origin.focus();};",`diagnosticKeep.onclick=()=>settleSelectionIntent(false);diagnosticDiscard.onclick=()=>settleSelectionIntent(true);diagnosticDialog.oncancel=event=>{event.preventDefault();settleSelectionIntent(false);};diagnosticDialog.onclose=()=>{if(diagnosticDialog.open)return;const intent=ordinaryIntent??diagnosticIntent;ordinaryIntent=undefined;diagnosticIntent=undefined;if(intent?.origin.isConnected)intent.origin.focus();};`);
rep("entity.onchange = () => {\n  dirtySelectionForms.clear();","function commitSelection(target:string):void {\n  showEntityPage(target);\n  dirtySelectionForms.clear();");
rep("  scheduleDraw();\n};\nfield.onchange = readField;","  scheduleDraw();\n}\nentity.onchange = () => {const target=entity.value;if(entity.value!==committedEntity){entity.value=committedEntity;if(entity.value!==committedEntity)showEntityPage(committedEntity);}++pickGeneration;requestOrdinarySelection(target,entity,()=>true);};\nfield.onchange = readField;");
rep("function showDiagnostics(view = model?.typePreview?.view ?? placedPreview(model)): void {",`type OrdinaryIntent={owner:Model;view:Preview|undefined;edit:object;selected:string;generation:number;draftEpoch:number;draft:DiagnosticDraftSnapshot;target:string;origin:HTMLElement;fresh:()=>boolean};
let ordinaryIntent:OrdinaryIntent|undefined;
function validOrdinaryIntent(i:OrdinaryIntent):boolean {const draft=captureDiagnosticDraft();return i.origin.isConnected&&model===i.owner&&(i.owner.typePreview?.view??placedPreview(i.owner))===i.view&&editIdentity===i.edit&&entity.value===i.selected&&committedEntity===i.selected&&pickGeneration===i.generation&&diagnosticDraftEpoch===i.draftEpoch&&!!draft&&sameDiagnosticDraft(i.draft,draft)&&!entity.disabled&&i.owner.entities.has(i.target)&&!replaceModel.open&&!draftChooser.open&&!recoveryPanel.isOpen()&&i.fresh();}
function settleSelectionIntent(accept:boolean):void {if(!ordinaryIntent){settleDiagnosticIntent(accept);return;}const i=ordinaryIntent;ordinaryIntent=undefined;if(diagnosticDialog.open)diagnosticDialog.close();if(accept&&validOrdinaryIntent(i)){commitSelection(i.target);entity.focus();}else if(i.origin.isConnected)i.origin.focus();}
function requestOrdinarySelection(target:string,origin:HTMLElement,fresh:()=>boolean):void {const owner=model;if(!locale||!owner||diagnosticDialog.open||target===committedEntity||!owner.entities.has(target))return;const draft=captureDiagnosticDraft();if(!draft){setStatus("findingDraftLimit");return;}const i:OrdinaryIntent={owner,view:owner.typePreview?.view??placedPreview(owner),edit:editIdentity,selected:committedEntity,generation:pickGeneration,draftEpoch:diagnosticDraftEpoch,draft,target,origin,fresh};if(!validOrdinaryIntent(i)){setStatus("findingStale");return;}ordinaryIntent=i;if(!diagnosticDraftPending(owner)){settleSelectionIntent(true);return;}const text=labels[locale];diagnosticMessage.textContent=text.findingDirty;diagnosticKeep.textContent=text.findingKeep;diagnosticDiscard.textContent=text.findingDiscard;diagnosticDialog.showModal();diagnosticKeep.focus();}
function showDiagnostics(view = model?.typePreview?.view ?? placedPreview(model)): void {`);
rep(`      } else if (target) {
        if (entity.value !== target) showEntityPage(target);
        readEntity();
        scheduleDraw();
      }`,`      } else if (target && target !== committedEntity) {
        requestOrdinarySelection(target,canvas,valid);
      }`);
export const updates=new Map([[app,source]]);
export function register(){plugin({name:"ordinary-selection-r164",setup(build){build.onLoad({filter:/app[.]ts$/},args=>args.path===app?{contents:updates.get(app)!,loader:"ts",resolveDir:dirname(app)}:undefined);}});}
