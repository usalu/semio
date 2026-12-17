import assert from "node:assert/strict";import ts from "typescript";import {resolve,dirname} from "node:path";
const nail=await import("./compose-wood-nail-gun-contact-full.mjs");const overlay=new Map(nail.plannedEdits.map(([path,,after])=>[resolve(path),after]));
const path=resolve("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts"),source=overlay.get(path)??await Bun.file(path).text();const stub=resolve(dirname(path),"__semio_slot_ieee_stub.d.ts"),test=resolve(dirname(path),"__semio_slot_type_law.ts"),texts=new Map([[path,source],[stub,'export type Binary64={bits:bigint};export function parseBinary64(v:unknown):Binary64;export function binary64Value(v:Binary64):number;'],[test,`import type {Process3dMeasure,Process3dMeasureRecipe} from "./snapshot";
type Nail=Extract<Process3dMeasure,{measure:"nailGunContact"}>;
type Recipe=Extract<Process3dMeasureRecipe,{recipe:"nailGunContact"}>;
declare const nail:Nail;declare const recipe:Recipe;
const id:string=nail.backingInput;const contact:boolean=nail.contactDepressed;const trigger:boolean=nail.triggerIntent;
const corner:[typeof nail.radius,typeof nail.radius,typeof nail.radius]=nail.tableMin;
const bindings:[string,string,string]=recipe.bodyOffset;
// @ts-expect-error backing revision is text
const bad:string=nail.contactDepressed;
// @ts-expect-error pose is not part of this event
const pose=nail.pose;
void [id,contact,trigger,corner,bindings,bad,pose];
`]]);const options={noEmit:true,strict:true,skipLibCheck:true,target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true},host=ts.createCompilerHost(options),read=host.readFile.bind(host),exists=host.fileExists.bind(host);host.readFile=p=>texts.get(resolve(p))??read(p);host.fileExists=p=>texts.has(resolve(p))||exists(p);host.resolveModuleNames=(names,containing)=>names.map(name=>name==="./snapshot"?{resolvedFileName:path,extension:ts.Extension.Ts}:name==="@semio-tech/framework/value/ieee754"?{resolvedFileName:stub,extension:ts.Extension.Dts}:ts.resolveModuleName(name,containing,options,host).resolvedModule);
const program=ts.createProgram([path,stub,test],options,host);const errors=ts.getPreEmitDiagnostics(program);for(const d of errors){const pos=d.file?.getLineAndCharacterOfPosition(d.start??0);console.log(d.code,(pos?.line??-1)+1,(pos?.character??-1)+1,ts.flattenDiagnosticMessageText(d.messageText, ' '));} process.exitCode=errors.length?1:0;
