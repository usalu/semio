import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { before, after, base, root } from "./root-worker-mount-plan.mjs";
const require=createRequire(join(root,"package.json")), ts=require("typescript"), Ajv=require("ajv");
const schemaPath=[...after.keys()].find(p=>p.endsWith("plugin-module/🌎️hub-source/🧬️schema/🔣️.json"));
const schema=JSON.parse(after.get(schemaPath)), oracle=new Ajv({strict:false}).compile(schema.$defs.PluginModuleStoreV1);
if(!oracle(schema["x-semio-constants"])||oracle({...schema["x-semio-constants"],workerScript:"/nested/worker.js"}))throw Error("schema oracle failed");
const patchMap=new Map([...after].map(([p,s])=>[resolve(root,p),s])), pluginPath=resolve(root,base.newFile);
const smokePath=join(root,".semio-virtual-root-worker-check.ts");
patchMap.set(smokePath,`import { PLUGIN_MODULE_STORE_V1 } from "@semio-tech/framework/plugin-module/hub-source/schema";\nimport type { OwnedBuildConfig } from "@semio-tech/ui-react/build-tooling";\nimport { originWorkerVitePlugin } from ${JSON.stringify("./"+base.newFile)};\nconst value: string = PLUGIN_MODULE_STORE_V1.workerScript;\nconst config: OwnedBuildConfig = { plugins: [originWorkerVitePlugin("/source.ts", value)] };\nvoid config;\n`);
const options={noEmit:true,strict:true,skipLibCheck:true,target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,resolveJsonModule:true,types:["node"]};
const host=ts.createCompilerHost(options), oldRead=host.readFile.bind(host), oldExists=host.fileExists.bind(host), oldGet=host.getSourceFile.bind(host);
const virtualDirs=new Set();for(const path of patchMap.keys()){let dir=dirname(path);while(dir.startsWith(root)){virtualDirs.add(dir);if(dir===root)break;dir=dirname(dir)}}
const oldDir=host.directoryExists?.bind(host), oldReal=host.realpath?.bind(host);
host.directoryExists=p=>virtualDirs.has(resolve(p))||(oldDir?.(p)??false);
host.realpath=p=>patchMap.has(resolve(p))?resolve(p):(oldReal?.(p)??p);
host.readFile=p=>patchMap.get(resolve(p))??oldRead(p);host.fileExists=p=>patchMap.has(resolve(p))||oldExists(p);
host.getSourceFile=(name,lang,onError,newFile)=>patchMap.has(resolve(name))?ts.createSourceFile(name,patchMap.get(resolve(name)),lang,true):oldGet(name,lang,onError,newFile);
const program=ts.createProgram([pluginPath,smokePath],options,host), errors=ts.getPreEmitDiagnostics(program).filter(d=>d.category===ts.DiagnosticCategory.Error);
if(errors.length){console.error(ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:()=>root,getCanonicalFileName:x=>x,getNewLine:()=>"\n"}));process.exit(1)}
console.log(`Schema oracle passed and virtual schema/package/owned-interface wiring typechecked; ${before.size} live bases stayed read-only.`);
