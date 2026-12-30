/** 🧱 Builds the material-aware column candidate over pinned R119 source. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { applyColumnDepthGuard } from "./ifc-column-depth-guard-overlay.ts";
import { applyColumnFinitePreview } from "./ifc-column-finite-preview-ui.ts";
import { applyBeamFinitePreview, renameRectangularPredicate } from "./ifc-beam-finite-preview-ui.ts";
import { applyColumnDuplicate } from "./ifc-column-duplicate-overlay.ts";
import { applyColumnDuplicateUi } from "./ifc-column-duplicate-ui.ts";
import { applyColumnMaterialUnique } from "./ifc-column-material-unique-overlay.ts";
import { applyColumnMaterial } from "./ifc-column-material-overlay.ts";
const output=process.argv[2];assert.ok(output);
const subset=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),prototype=join(subset,"🧪️prototype"),extrusion=join(prototype,"extrusion.ts");
const hash=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex"),planBytes=await readFile(join(import.meta.dirname,"🗑️generated/ifc-r119-source/plan.json"));
assert.equal(hash(planBytes),"f564e3ebaac3bfc3cb1eeaea1e3124b92254b1392043fef55ca1e1b1a78037f1");
const plan: {file:string;to:string}[]=JSON.parse(planBytes.toString());
const captured=new Map<string,string>();for(const row of plan){const file=resolve(row.file),text=await readFile(file,"utf8");assert.equal(hash(text),row.to,row.file);captured.set(file,text);}
const original=captured.get(extrusion)!;assert.ok(original);const adapted=applyColumnMaterialUnique(applyColumnMaterial(original));
const successorPlan=await readFile(join(import.meta.dirname,"🗑️generated/ifc-r121-after-r119/plan.json"));assert.equal(hash(successorPlan),"7c6df1f04fe6f006ef21a52bbcd4e0e74c058435063335418e856cb26c0626b6");assert.equal(hash(adapted),JSON.parse(successorPlan.toString())[0].to);
const guarded=applyColumnDepthGuard(adapted);
const app=join(prototype,"app.ts"),duplicate=join(prototype,"duplicate-wall.ts");
const duplicated=applyColumnDuplicateUi(captured.get(app)!);
const finite=process.argv.includes("--finite-column-preview");
assert.ok(finite && process.argv.includes("--finite-beam-preview"));
const helper=finite ? await readFile(join(import.meta.dirname,"ifc-column-preview-guard.ts"),"utf8") : "";
if(finite) assert.equal(hash(helper),"8c486b04d2a5aa5ad59c1a27e94146ec4279dfa29d9f2bdb6cfa85555e897eab");
const sources=new Map([[extrusion,guarded.trimEnd()+"\n\n"+renameRectangularPredicate(helper)],[app,applyBeamFinitePreview(applyColumnFinitePreview(duplicated))],[duplicate,applyColumnDuplicate(captured.get(duplicate)!)] ]);
if(output==="--export-source"){
 const dir=resolve(process.argv[3]??"");assert.equal(dirname(dir),join(import.meta.dirname,"🗑️generated"));await mkdir(dir);
 const changes=[];for(const [index,[file,proposed]] of [...sources].entries()){const before=captured.get(file)!;assert.ok(before);await writeFile(join(dir,index+".original"),before,{flag:"wx"});await writeFile(join(dir,index+".proposed"),proposed,{flag:"wx"});changes.push({file:relative(process.cwd(),file).split(sep).join("/"),from:hash(before),to:hash(proposed),bytes:Buffer.byteLength(proposed)});}
 await writeFile(join(dir,"plan.json"),JSON.stringify(changes,null,2)+"\n",{flag:"wx"});console.log(JSON.stringify({directory:dir,files:changes.length}));process.exit(0);
}
if(output==="--typecheck"){
 const ts:typeof import("typescript")=createRequire(import.meta.url)("typescript");
 const options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true};
 const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);
 host.getSourceFile=(name,language,onError,createNew)=>{const file=resolve(name),source=sources.get(file)??captured.get(file);return source===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,source,language,true);};
 const errors=ts.getPreEmitDiagnostics(ts.createProgram([join(prototype,"app.ts")],options,host));
 assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:file=>file,getNewLine:()=>"\n"}));
 console.log("Material column candidate passed strict TypeScript.");process.exit(0);
}
const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"column-material",setup(builder){builder.onLoad({filter:/(?:app|extrusion|duplicate-wall)\.ts$/u},({path})=>{const contents=sources.get(resolve(path));return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(path)};});}}]});
try{await import(pathToFileURL(join(prototype,"build.ts")).href);}finally{Bun.build=build;}
