/** 🧰 Builds the combined wall dimensions and viewport-fit candidate. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdir,readFile,writeFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {dirname,join,relative,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {applyWallDimensionsInspection,applyWallDimensionsAuthority} from "./ifc-wall-dimensions-overlay.ts";
import {applyWallDimensionsUi} from "./ifc-wall-dimensions-ui.ts";
import {applyFitOrientation} from "./ifc-r129-fit-overlay.ts";
const destination=process.argv[2];assert.ok(destination);const scratch=resolve(import.meta.dirname,"🗑️generated"),prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),hash=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
const entries=[
 ["extrusion.ts","fbebea0fcd61281e9f93be298479c7cf5f7ef95132ba5ff1f3b7b8f4134b51d7",applyWallDimensionsInspection],
 ["app.ts","9af7e9f9666e8c063713dcca6774e6f53ccd878ce7d47eb33abed683b9a9506b",applyWallDimensionsUi],
 ["duplicate-wall.ts","a01e4ff8025ee0536cdba5c1ef891003bbb52d55fb486a8acb54cd1883c1cbb2",applyWallDimensionsAuthority],
 ["viewport-input.ts","86bfec1586d3511b850645dd3e7d9e167f4b2a24a25265d52c20397b7ea996a7",applyFitOrientation]
] as const;
const installedPins = [
  "a24079dca2eebe8b10fb0f616b1b958300fabafb26737ffe77f3eb4d05fd40cf",
  "50e78b3dfcc2590cbe66722b11f2307a4c18c1df835716a3d9f7529e90e33917",
  "7743859a6a7e62f6227d17d5c7280458119a74e0a50d85f1746e2b39d7fc1ec0",
  "2a8836424ca7bf335edb9d6652b755d7735281db5e4861939cdfa113e0a50d5f",
];
const inputs = await Promise.all(entries.map(async ([name, before, apply], index) => {
  const file = join(prototype, name);
  const bytes = await readFile(file, "utf8");
  return { file, before, apply, bytes, pin: hash(bytes), after: installedPins[index] };
}));
const installed = inputs.every(entry => entry.pin === entry.after);
assert.ok(installed || inputs.every(entry => entry.pin === entry.before), "Wall/Fit source generation differs from exact R129 and R130");
const originals = new Map<string,string>(), sources = new Map<string,string>();
for (const entry of inputs) {
  if (!installed) originals.set(entry.file, entry.bytes);
  sources.set(entry.file, installed ? entry.bytes : entry.apply(entry.bytes));
}
if(destination==="--verify-only"){console.log(JSON.stringify({generation:installed?"R130":"R129",files:entries.length}));process.exit(0);}
assert.ok(destination !== "--export-source" || !installed, "Use the authenticated R129 to R130 archive for an installed source generation");
if(destination==="--export-source"){const dir=resolve(process.argv[3]??"");assert.equal(dirname(dir),scratch);await mkdir(dir);const changes=[];for(const [index,[file,proposed]] of [...sources].entries()){const before=originals.get(file)!;await writeFile(join(dir,index+".original"),before,{flag:"wx"});await writeFile(join(dir,index+".proposed"),proposed,{flag:"wx"});changes.push({file:relative(process.cwd(),file).split(sep).join("/"),from:hash(before),to:hash(proposed),bytes:Buffer.byteLength(proposed)});}await writeFile(join(dir,"plan.json"),JSON.stringify(changes,null,2)+"\n",{flag:"wx"});console.log(JSON.stringify({directory:dir,files:changes.length}));process.exit(0);}
if(destination==="--typecheck"){const ts:typeof import("typescript")=createRequire(import.meta.url)("typescript"),options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true},host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);host.getSourceFile=(name,language,onError,createNew)=>{const file=resolve(name),text=sources.get(file);return text===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,text,language,true)};const errors=ts.getPreEmitDiagnostics(ts.createProgram([join(prototype,"app.ts")],options,host));assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:file=>file,getNewLine:()=>"\n"}));console.log("Wall dimensions and fit passed strict TypeScript.");process.exit(0);}
const output=resolve(destination);assert.ok(output.startsWith(scratch+sep));const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"wall-dimensions-fit",setup(builder){builder.onLoad({filter:/(?:app|extrusion|duplicate-wall|viewport-input)\.ts$/u},({path})=>{const contents=sources.get(resolve(path));return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(path)};});}}]});try{await import(pathToFileURL(join(prototype,"build.ts")).href);}finally{Bun.build=build;}
