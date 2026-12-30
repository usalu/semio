import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {plugin} from "bun";
export const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
export const preimage="d2b9a1bf395c26d791a4f463f0a4f0f5b26d8c3b050f8ce659968c35ceb37c7c";
const original=readFileSync(path,"utf8");
if(createHash("sha256").update(original).digest("hex")!==preimage)throw Error("R156 app preimage changed");
const replace=(s:string,before:string,after:string)=>{if(s.split(before).length!==2)throw Error("property app anchor: "+before.slice(0,100));return s.replace(before,after);};
const panel=resolve(import.meta.dirname,"ifc-earlier-property-panel.ts");
let source=`import {createEarlierPropertyPanel} from ${JSON.stringify(panel)};\n`+original;
source=replace(source,"let model: Model | undefined;",`let model: Model | undefined;
let propertySelectionModel:Model|undefined,propertySelectionProduct="",propertySelectionToken:object={};
const earlierProperties=createEarlierPropertyPanel(document,session=>{
 if(!(session instanceof EditionSession))return undefined;
 return {
  readProperties:(product,requestId,control)=>session.readProperties(product,requestId,control),
  editPropertyAtRevision:async()=>{throw Error("Property editing is not enabled");}
 };
},()=>{},4096,false);`);
source=replace(source,'  cancel.disabled = !operation;\n}',`  cancel.disabled = !operation;
  const propertyProduct=selected?entity.value:"";
  if(propertySelectionModel!==model||propertySelectionProduct!==propertyProduct){
   propertySelectionModel=model;propertySelectionProduct=propertyProduct;propertySelectionToken={};
  }
  earlierProperties.update(model&&source&&source.edition!=="IFC4X3_ADD2"&&selected?
   {model,session:source.session,selection:propertySelectionToken,product:selected.id}:undefined,locale,locked||opening);
}`);
source=replace(source,'function selectedProperty(): ScalarProperty | undefined {','function selectedProperty(): ScalarProperty | undefined {\n  if(model?.source.edition!=="IFC4X3_ADD2")return undefined;');
source=replace(source,'function readProperty(): void {','function readProperty(): void {\n  if(model?.source.edition!=="IFC4X3_ADD2")return;');
source=replace(source,'function showProperties(prefer?: string): void {','function showProperties(prefer?: string): void {\n  if(model?.source.edition!=="IFC4X3_ADD2")return;');
source=replace(source,'propertyPrevious.onclick = () => { propertyPage--; showProperties(); };','propertyPrevious.onclick = () => { if(model?.source.edition==="IFC4X3_ADD2"){propertyPage--; showProperties();} };');
source=replace(source,'propertyNext.onclick = () => { propertyPage++; showProperties(); };','propertyNext.onclick = () => { if(model?.source.edition==="IFC4X3_ADD2"){propertyPage++; showProperties();} };');
source=replace(source,'function showEditionEdit(current: Model, change: EditionChange, command: EditionEdit): void {','function showEditionEdit(current: Model, change: EditionChange, command: EditionEdit): void {\n  if(model===current)earlierProperties.invalidate();');
export {source};
export const postimage=createHash("sha256").update(source).digest("hex");
export function register():void {plugin({name:"earlier-property-app-shadow",setup(build){build.onLoad({filter:/app\.ts$/},args=>args.path===path?{contents:source,loader:"ts"}:undefined);}});}
