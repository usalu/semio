import {test,expect} from "bun:test";
import {resolve,join} from "node:path";
import ts from "typescript";

test("runway typechecks against the bounded actual port shapes",()=>{
 const source=resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🛣️runway/🟦️.ts"),virtual=resolve(".cache/runway-types"),stubs=new Map<string,string>([
  [join(virtual,"routing.d.ts"),"export function requireIssuedResourceControlRefinementV1(a:unknown,b:unknown):void;"],
  [join(virtual,"control.d.ts"),"export type ResourceLeaseControl = {signal:AbortSignal;remainingMilliseconds():number|null};"],
  [join(virtual,"tempfail.d.ts"),"export function isArtifactCompilerTempfailV1(value:unknown):boolean; export function tempfailPauseV1(round:number):number;"],
  [join(virtual,"growth.d.ts"),`export type GrantGrowthPortV1=Readonly<{local:()=>unknown;fleet:()=>unknown;acquire:(request:Readonly<{unit:string;extraMegabytes:number;floorMegabytes?:number;signal:AbortSignal;waitMilliseconds:number;write:(line:string)=>void;recalculate?:()=>number;retry?:Readonly<{waitMilliseconds:number;queuedMegabytes:number;queuedSinceMs?:number;valid:()=>boolean}>}>)=>Promise<Readonly<{granted:true;release:()=>void;megabytes?:number;revoked?:AbortSignal}>|Readonly<{granted:false;reason:"timeout"|"cancelled"|"authentication";queuedMegabytes?:number;queuedSinceMs?:number}>>}>;`],
 ]),options:ts.CompilerOptions={noEmit:true,skipLibCheck:true,target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,strict:true,types:[]},host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);
 host.getSourceFile=(name,lang,onError,create)=>stubs.has(name)?ts.createSourceFile(name,stubs.get(name)!,lang,true):read(name,lang,onError,create);
 host.resolveModuleNames=names=>names.map(name=>({resolvedFileName:join(virtual,name.includes("routing")?"routing.d.ts":name==="@semio-tech/process/leases"?"control.d.ts":name==="../🟦️.ts"?"tempfail.d.ts":"growth.d.ts"),extension:ts.Extension.Dts,isExternalLibraryImport:true}));
 const program=ts.createProgram([source],options,host),diagnostics=ts.getPreEmitDiagnostics(program).map(d=>`${d.code}: ${ts.flattenDiagnosticMessageText(d.messageText," ")}`);expect(diagnostics).toEqual([]);
});
