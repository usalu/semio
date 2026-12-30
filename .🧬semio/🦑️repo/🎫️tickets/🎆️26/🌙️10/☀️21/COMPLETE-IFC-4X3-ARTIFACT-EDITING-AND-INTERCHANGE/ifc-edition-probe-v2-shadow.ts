import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile,writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import pins from "./ifc-edition-probe-pins.json";

const output=process.argv[2];assert.ok(output);
const proto=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),scratch=resolve(import.meta.dirname,"🗑️generated");
const sha=(text:string)=>createHash("sha256").update(text).digest("hex"),diff=createRequire(import.meta.url)("diff") as typeof import("diff");
assert.equal(sha(await readFile(join(proto,"viewport-input.ts"),"utf8")),"ad9587722c77290f5aec113155c4f78c656d9062a92a5bfac1d511ff9737fb2b","viewport dependency changed");
const patch=await readFile(join(import.meta.dirname,"ifc-edition-probe-v2.patch"),"utf8"),parts=diff.parsePatch(patch),sources=new Map<string,string>();
for(const part of parts){
 assert.ok(part.oldFileName?.startsWith("a/") && part.newFileName?.startsWith("b/"));
 assert.equal(part.oldFileName.slice(2),part.newFileName.slice(2));
 const relative=part.oldFileName.slice(2),file=resolve(relative),before=await readFile(file,"utf8");
 assert.equal(sha(before),(pins as Record<string,string>)[relative],`source preimage ${relative}`);
 const after=diff.applyPatch(before,part);assert.equal(typeof after,"string");assert.ok(!sources.has(file));sources.set(file,after as string);
}
assert.equal(sources.size,Object.keys(pins).length);
if(output==="--plan"){
 const inputs=["ifc-edition-probe-v2-shadow.ts","ifc-edition-probe-pins.json","ifc-edition-probe-v2.patch","ifc-edition-probe-v2-patch.py","ifc-edition-probe.ts"];
 const tools=await Promise.all(inputs.map(async file=>({file,sha256:sha(await readFile(join(import.meta.dirname,file),"utf8"))})));
 const changes=await Promise.all([...sources.entries()].sort(([a],[b])=>a<b?-1:a>b?1:0).map(async ([file,after])=>{const before=await readFile(file,"utf8"),name=relative(process.cwd(),file);assert.equal(sha(before),(pins as Record<string,string>)[name]);return {file:name,from:sha(before),to:sha(after),bytes:Buffer.byteLength(after)};}));
 let composed="";
 for(const row of changes){const before=await readFile(resolve(row.file),"utf8"),after=sources.get(resolve(row.file))!;composed+=diff.createTwoFilesPatch("a/"+row.file,"b/"+row.file,before,after,"","");}
 const plan=JSON.stringify({version:1,tools,changes},null,2)+"\n";
 await writeFile(join(scratch,"ifc-edition-probe-v2-plan.json"),plan,{flag:"wx"});
 await writeFile(join(scratch,"ifc-edition-probe-v2-composed.patch"),composed,{flag:"wx"});
 console.log(JSON.stringify({plan:sha(plan),patch:sha(composed),files:changes.length}));process.exit(0);
}
if(output==="--typecheck"){
 const ts:typeof import("typescript")=createRequire(import.meta.url)("typescript");
 const options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true};
 const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);
 host.getSourceFile=(name,language,onError,createNew)=>{const contents=sources.get(resolve(name));return contents===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,contents,language,true);};
 const errors=ts.getPreEmitDiagnostics(ts.createProgram([join(proto,"app.ts"),join(proto,"edition-worker.ts")],options,host));
 assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:file=>file,getNewLine:()=>"\n"}));
 console.log(JSON.stringify({typecheck:"pass",files:sources.size,patch:sha(patch)}));process.exit(0);
}
assert.ok(resolve(output).startsWith(scratch+sep));
const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"edition-probe-shadow",setup(builder){builder.onLoad({filter:/\.ts$/u},({path})=>{const contents=sources.get(resolve(path));return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(path)};});}}]});
try{await import(pathToFileURL(join(proto,"build.ts")).href);}finally{Bun.build=build;}
