/** 🧰️ Builds the material-duplicate successor from the pinned R125 source overlay. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdir,readFile,writeFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {dirname,join,relative,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {applyMaterialColumnInspection,applyMaterialColumnDuplicate,applyMaterialColumnDuplicateUi} from "./ifc-column-duplicate-material-overlay.ts";
const destination=process.argv[2];assert.ok(destination);const scratch=resolve(import.meta.dirname,"🗑️generated");
const previous=join(scratch,"ifc-r125-source"),planBytes=await readFile(join(previous,"plan.json")),hash=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");assert.equal(hash(planBytes),"2a52e9de28e5268251a0b56b8a0a93288d13bcc86e332299501880915756901a");const rows:{file:string;from:string;to:string}[]=JSON.parse(planBytes.toString()),base:string[]=[],live:string[]=[];for(let i=0;i<rows.length;i++){const text=await readFile(join(previous,`${i}.proposed`),"utf8"),current=await readFile(resolve(rows[i]!.file),"utf8");assert.equal(hash(text),rows[i]!.to);base.push(text);live.push(current)}
const sources=new Map([[resolve(rows[0]!.file),applyMaterialColumnInspection(base[0]!)],[resolve(rows[1]!.file),applyMaterialColumnDuplicateUi(base[1]!)],[resolve(rows[2]!.file),applyMaterialColumnDuplicate(base[2]!)]]),prototype=dirname(resolve(rows[1]!.file));
const acceptedPlan=await readFile(join(scratch,"ifc-r126-source","plan.json"));
assert.equal(hash(acceptedPlan),"c80e3db63c0ea63bf947a06b8bb22877e2d4fe50f642dc7e6e1be708b5b10d5b");
const accepted:{file:string;from:string;to:string}[]=JSON.parse(acceptedPlan.toString());
assert.deepEqual(accepted.map(row=>({file:row.file,from:row.from})),rows.map(row=>({file:row.file,from:row.from})));
for(const row of accepted) assert.equal(hash(sources.get(resolve(row.file))!),row.to,row.file);
const predecessor=rows.every((row,i)=>hash(live[i]!)===row.from);
const ordinary=accepted.every((row,i)=>hash(live[i]!)===row.to);
assert.ok(predecessor || ordinary,"The prototype must use one complete accepted source generation.");
if(destination==="--export-source"){assert.ok(predecessor,"The accepted source is already installed.");const dir=resolve(process.argv[3]??"");assert.equal(dirname(dir),scratch);await mkdir(dir);const changes=[];for(let i=0;i<rows.length;i++){const file=resolve(rows[i]!.file),proposed=sources.get(file)!;await writeFile(join(dir,`${i}.original`),live[i]!,{flag:"wx"});await writeFile(join(dir,`${i}.proposed`),proposed,{flag:"wx"});changes.push({file:relative(process.cwd(),file).split(sep).join("/"),from:hash(live[i]!),to:hash(proposed),bytes:Buffer.byteLength(proposed)});}await writeFile(join(dir,"plan.json"),JSON.stringify(changes,null,2)+"\n",{flag:"wx"});console.log(JSON.stringify({directory:dir,files:changes.length}));process.exit(0)}
if(destination==="--typecheck"){const ts:typeof import("typescript")=createRequire(import.meta.url)("typescript"),options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true},host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);host.getSourceFile=(name,language,onError,createNew)=>{const file=resolve(name),text=sources.get(file);return text===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,text,language,true)};const errors=ts.getPreEmitDiagnostics(ts.createProgram([join(prototype,"app.ts")],options,host));assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:file=>file,getNewLine:()=>"\n"}));console.log("Material column duplicate passed strict TypeScript.");process.exit(0)}
const output=resolve(destination);assert.ok(output.startsWith(scratch+sep));
if(ordinary){await import(pathToFileURL(join(prototype,"build.ts")).href);process.exit(0)}
const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"material-column-duplicate",setup(builder){builder.onLoad({filter:/(?:app|extrusion|duplicate-wall)\.ts$/u},({path})=>{const contents=sources.get(resolve(path));return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(path)};});}}]});try{await import(pathToFileURL(join(prototype,"build.ts")).href);}finally{Bun.build=build;}
