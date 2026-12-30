/** 🧱 Builds the material-aware column candidate over pinned R119 source. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { applyColumnMaterialUnique } from "./ifc-column-material-unique-overlay.ts";
import { applyColumnDepthGuard } from "./ifc-column-depth-guard-overlay.ts";
import { applyColumnMaterial } from "./ifc-column-material-overlay.ts";
const output=process.argv[2];assert.ok(output);
const subset=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),prototype=join(subset,"🧪️prototype"),extrusion=join(prototype,"extrusion.ts");
const hash=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex"),planBytes=await readFile(join(import.meta.dirname,"🗑️generated/ifc-r119-source/plan.json"));
assert.equal(hash(planBytes),"f564e3ebaac3bfc3cb1eeaea1e3124b92254b1392043fef55ca1e1b1a78037f1");
const plan: {file:string;to:string}[]=JSON.parse(planBytes.toString());
const captured=new Map<string,string>();for(const row of plan){const file=resolve(row.file),text=await readFile(file,"utf8");assert.equal(hash(text),row.to,row.file);captured.set(file,text);}
const original=captured.get(extrusion)!;assert.ok(original);const material=applyColumnMaterial(original);
const unique=process.argv.includes("--unique-guid");
const guarded=process.argv.includes("--no-column-depth-fallback");
assert.ok(!guarded || unique);
const identified=unique?applyColumnMaterialUnique(material):material;
const adapted=guarded?applyColumnDepthGuard(identified):identified;
if(output==="--export-source"){
 const dir=resolve(process.argv[3]??"");assert.equal(dirname(dir),join(import.meta.dirname,"🗑️generated"));await mkdir(dir);
 await writeFile(join(dir,"0.original"),original,{flag:"wx"});await writeFile(join(dir,"0.proposed"),adapted,{flag:"wx"});
 const changes=[{file:relative(process.cwd(),extrusion).split(sep).join("/"),from:hash(original),to:hash(adapted),bytes:Buffer.byteLength(adapted)}];await writeFile(join(dir,"plan.json"),JSON.stringify(changes,null,2)+"\n",{flag:"wx"});console.log(JSON.stringify({directory:dir,files:1}));process.exit(0);
}
if(output==="--typecheck"){
 const ts:typeof import("typescript")=createRequire(import.meta.url)("typescript");
 const options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true};
 const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);
 host.getSourceFile=(name,language,onError,createNew)=>{const file=resolve(name),source=file===extrusion?adapted:captured.get(file);return source===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,source,language,true);};
 const errors=ts.getPreEmitDiagnostics(ts.createProgram([join(prototype,"app.ts")],options,host));
 assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:file=>file,getNewLine:()=>"\n"}));
 console.log("Material column candidate passed strict TypeScript.");process.exit(0);
}
const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"column-material",setup(builder){builder.onLoad({filter:/extrusion\.ts$/u},({path})=>resolve(path)===extrusion?{contents:adapted,loader:"ts",resolveDir:dirname(path)}:undefined);}}]});
try{await import(pathToFileURL(join(prototype,"build.ts")).href);}finally{Bun.build=build;}
