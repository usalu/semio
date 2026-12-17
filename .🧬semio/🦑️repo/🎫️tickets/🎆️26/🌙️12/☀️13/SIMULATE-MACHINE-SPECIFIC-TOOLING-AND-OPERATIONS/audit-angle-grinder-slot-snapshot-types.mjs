import assert from "node:assert/strict";import ts from "typescript";import {resolve,dirname} from "node:path";
const layers=await import("./compose-angle-grinder-slot-static.mjs");const overlay=new Map(layers.plannedEdits.map(([path,,after])=>[resolve(path),after]));
const path=resolve("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts"),source=overlay.get(path)??await Bun.file(path).text();const stub=resolve(dirname(path),"__semio_slot_ieee_stub.d.ts"),test=resolve(dirname(path),"__semio_slot_type_law.ts"),texts=new Map([[path,source],[stub,'export type Binary64={bits:bigint};export function parseBinary64(v:unknown):Binary64;export function binary64Value(v:Binary64):number;'],[test,`import {parseProcessBrepChild,parseProcessFlowChild,type ArtifactChildHandle,type Process3dSnapshot} from "./snapshot";
declare let value:Process3dSnapshot;
const brep:"brep"=value.stockSolid.target.dialect.subset;
const flow:"flow"=value.steps.target.dialect.subset;
const tool:"brep"=value.toolSolids[0].target.dialect.subset;
// @ts-expect-error stock may not become an image
value.stockSolid.target.dialect.subset="image";
// @ts-expect-error a flow child cannot be used as a tool
value.toolSolids.push(value.steps);
declare const raw:ArtifactChildHandle;
const reconstructed:Pick<Process3dSnapshot,"stockSolid"|"steps"|"toolSolids">={stockSolid:parseProcessBrepChild(raw),steps:parseProcessFlowChild(raw),toolSolids:[parseProcessBrepChild(raw)]};
void [brep,flow,tool,reconstructed];
`]]);const options={noEmit:true,strict:true,skipLibCheck:true,target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true},host=ts.createCompilerHost(options),read=host.readFile.bind(host),exists=host.fileExists.bind(host);host.readFile=p=>texts.get(resolve(p))??read(p);host.fileExists=p=>texts.has(resolve(p))||exists(p);host.resolveModuleNames=(names,containing)=>names.map(name=>name==="./snapshot"?{resolvedFileName:path,extension:ts.Extension.Ts}:name==="@semio-tech/framework/value/ieee754"?{resolvedFileName:stub,extension:ts.Extension.Dts}:ts.resolveModuleName(name,containing,options,host).resolvedModule);
const program=ts.createProgram([path,stub],options,host);const errors=ts.getPreEmitDiagnostics(program);for(const d of errors){const pos=d.file?.getLineAndCharacterOfPosition(d.start??0);console.log(d.code,(pos?.line??-1)+1,(pos?.character??-1)+1,ts.flattenDiagnosticMessageText(d.messageText, ' '));} process.exitCode=errors.length?1:0;
