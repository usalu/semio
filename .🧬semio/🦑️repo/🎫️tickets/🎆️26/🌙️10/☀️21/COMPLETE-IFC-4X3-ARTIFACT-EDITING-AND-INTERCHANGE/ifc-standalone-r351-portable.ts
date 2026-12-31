/** 📦 Carries the authored IFC4 SI declaration independently of preview scale. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {app,prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {updates as decimal} from "./ifc-standalone-r350-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const edition=resolve(prototype,"edition.ts"),worker=resolve(prototype,"edition-worker.ts");
const units=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/📏️units/🟦️.ts");
const change=(source:string,before:string,after:string,count=1)=>{
  assert.equal(source.split(before).length-1,count,before);
  return source.replaceAll(before,()=>after);
};
export const updates=new Map(decimal);
const read=(path:string)=>updates.get(path)??readFileSync(path,"utf8");
let length=read(units);
const parser="/** 📐 Looks up the exact declared prefix of an IFC SI length unit. */\nexport function ifcSiLengthPrefixPower(prefix:string|null|undefined):number|undefined {\n return prefix===null?0:prefix!==undefined&&Object.hasOwn(powers,prefix)?powers[prefix]:undefined;\n}\n";
length=change(length,"export type LengthUnitResult=",parser+"export type LengthUnitResult=");
length=change(length,'const prefix=values.enumeration(entity.args[2]),power=values.unset(entity.args[2])?0:prefix===undefined?undefined:powers[prefix];',
  'const power=ifcSiLengthPrefixPower(values.unset(entity.args[2])?null:values.enumeration(entity.args[2]));');
updates.set(units,length);

let loader=read(worker);
loader=change(loader,'import type {DepthLengthUnit}', 'import {readDepthLengthUnit,type DepthLengthUnit}');
loader=change(loader,"LengthUnitWork, DEFAULT_LENGTH_UNIT_LIMITS","LengthUnitWork, DEFAULT_LENGTH_UNIT_LIMITS, ifcSiLengthPrefixPower");
loader=change(loader,'async function resolveEarlierMeasurement<V>(graph: GeometryGraph<V>, progress: (work: number) => void = () => {}, signal?: AbortSignal): Promise<number | undefined> {',
  'type PreviewLength=Pick<EditionPreview,"metresPerUnit"|"declaredSiLength">;\n\nasync function resolveEarlierMeasurement<V>(graph: GeometryGraph<V>, progress: (work: number) => void = () => {}, signal?: AbortSignal): Promise<PreviewLength | undefined> {');
loader=change(loader,'   if (result.status === "resolved") return result.metresPerUnit;',"   if (result.status === \"resolved\") {\n    const metresPerUnit=result.metresPerUnit;\n    if(graph.standard!==\"IFC4\")return {metresPerUnit};\n    const ordinal=index.get(BigInt(result.unit)),declared=ordinal===undefined?undefined:graph.entity(ordinal);\n    if(declared?.name!==\"IFCSIUNIT\"||declared.constituentCount!==1)return {metresPerUnit};\n    const prefix=declared.args[2],scale10=ifcSiLengthPrefixPower(graph.values.unset(prefix)?null:graph.values.enumeration(prefix));\n    const unit=readDepthLengthUnit({kind:\"si\",scale10});\n    return unit?.kind===\"si\"&&10**unit.scale10===metresPerUnit?{metresPerUnit,declaredSiLength:unit}:{metresPerUnit};\n   }");
loader=change(loader,'fileName?: string, metresPerUnit?: number): EditionPreview','fileName?: string, measurement?: PreviewLength): EditionPreview');
loader=change(loader,'fileName, metresPerUnit };','fileName, ...measurement };');
loader=change(loader,'let metresPerUnit: number | undefined;','let measurement: PreviewLength | undefined;');
loader=change(loader,'metresPerUnit = await resolveEarlierMeasurement','measurement = await resolveEarlierMeasurement',2);
loader=change(loader,'preview(entities,scene,fileName,metresPerUnit)','preview(entities,scene,fileName,measurement)');
updates.set(worker,loader);

let session=read(edition);
session=change(session,'fileName?: string; metresPerUnit?: number };','fileName?: string; metresPerUnit?: number; declaredSiLength?: Extract<DepthLengthUnit,{kind:"si"}> };');
const previewValidator="const editionPreview=(value:unknown,allowDeclaredSiLength=false):value is EditionPreview=>{\n  if(!editionRecord(value)||!Array.isArray(value.entities)||!Array.isArray(value.meshes)||!Array.isArray(value.findings)||typeof value.limited!==\"boolean\")return false;\n  const scale=value.metresPerUnit;\n  if(scale!==undefined&&(typeof scale!==\"number\"||!Number.isFinite(scale)||scale<=0))return false;\n  if(value.declaredSiLength===undefined)return true;\n  const unit=readDepthLengthUnit(value.declaredSiLength);\n  return allowDeclaredSiLength&&unit?.kind===\"si\"&&10**unit.scale10===scale;\n};";
session=change(session,'const editionPreview=(value:unknown):value is EditionPreview=>\n  editionRecord(value)&&Array.isArray(value.entities)&&Array.isArray(value.meshes)&&Array.isArray(value.findings)&&typeof value.limited==="boolean";',previewValidator);
session=change(session,'editionPreview(data.preview));','editionPreview(data.preview,request.kind==="open"&&request.edition==="IFC4"));');
updates.set(edition,session);

let view=read(app);
view=change(view,'filename: string; metresPerUnit?: number; history?: never','filename: string; metresPerUnit?: number; declaredSiLength?: Extract<DepthLengthUnit,{kind:"si"}>; history?: never');
view=change(view,'const depthSiScales=Object.keys(depthUnitSymbols).map(Number);\n','');
view=change(view,'const columnDepthUnits = new WeakMap<Model,{product:string;unit:DepthLengthUnit}>();','const columnDepthUnits = new WeakMap<Model,{product:string;revision:string;unit:DepthLengthUnit}>();');
view=change(view,'const columnScale=source?.edition==="IFC4"?source.metresPerUnit:undefined;\nconst columnSiScale=columnScale===undefined?undefined:depthSiScales.find(scale=>10**scale===columnScale);',
  'const columnSiScale=source?.edition==="IFC4"?source.declaredSiLength?.scale10:undefined;');
view=change(view,'const inspectedColumnUnit=reviewedColumn?.product===committedEntity?reviewedColumn?.unit:undefined;',
  'const inspectedColumnUnit=reviewedColumn&&reviewedColumn.product===committedEntity&&source?.edition==="IFC4"&&reviewedColumn.revision===source.session.revision?reviewedColumn.unit:undefined;');
view=change(view,'columnDepthUnits.set(current,{product:id,unit:result.unit})','columnDepthUnits.set(current,{product:id,revision:result.revision,unit:result.unit})');
view=change(view,'const source = { edition, session, filename, metresPerUnit: outcome.metresPerUnit };',
  'const source = { edition, session, filename, metresPerUnit: outcome.metresPerUnit, declaredSiLength: outcome.declaredSiLength };');
updates.set(app,view);

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:existsSync(file)?sha(readFileSync(file,"utf8")):null,after:sha(text),bytes:Buffer.byteLength(text)}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-preview-declared-length",updates,plan,planFile:"ifc-standalone-r351-plan.json",
});
