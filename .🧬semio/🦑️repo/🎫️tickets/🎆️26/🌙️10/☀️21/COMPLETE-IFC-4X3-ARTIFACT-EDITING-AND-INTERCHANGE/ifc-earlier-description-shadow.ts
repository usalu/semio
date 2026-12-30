import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";

const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const scratch=resolve(import.meta.dirname,"🗑️generated"),destination=process.argv[2];
assert.ok(destination);
const plan=await readFile(join(import.meta.dirname,"ifc-earlier-description-plan.md"),"utf8");
const pins=new Map([...plan.matchAll(/- `([^`]+)` `([0-9a-f]{64})`/gu)].map(match=>[resolve(match[1]!),match[2]!]));
pins.set(join(prototype,"draft-replay.ts"),"fb0e055f43dba79146616ef198f9f2208708c6f42bfc6ceb6e86764fd0dc000d");
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
const sources=new Map<string,string>();
for(const patchName of ["owner","worker","shell"]){
 const patch=await readFile(join(import.meta.dirname,`ifc-earlier-description-${patchName}.patch`),"utf8");
 for(const section of patch.split(/(?=^--- a\/)/mu).filter(Boolean)){
  const lines=section.split("\n"),header=/^--- a\/(.+)$/u.exec(lines[0]!);assert.ok(header);
  const file=resolve(header[1]!),original=await readFile(file,"utf8");
  assert.equal(hash(original),pins.get(file),`source preimage ${file}`);assert.ok(!sources.has(file));
  const input=original.split("\n"),out:string[]=[];let cursor=0,index=2;
  while(index<lines.length&&lines[index]){
   const hunk=/^@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@/u.exec(lines[index++]!);assert.ok(hunk,"invalid hunk");
   const at=Number(hunk[1])-1;out.push(...input.slice(cursor,at));cursor=at;
   while(index<lines.length&&!lines[index]!.startsWith("@@ ")){
    const line=lines[index++]!;if(!line&&index===lines.length)break;
    const tag=line[0],body=line.slice(1);
    if(tag===" "||tag==="-")assert.equal(input[cursor++],body,"hunk preimage");
    if(tag===" "||tag==="+")out.push(body);
    assert.ok(tag===" "||tag==="-"||tag==="+");
   }
  }
  out.push(...input.slice(cursor));sources.set(file,out.join("\n"));
 }
}
assert.equal(sources.size,6);
if (process.argv.includes("--zip-localization")) {
 const {applyZipLocalization}=await import("./ifc-zip-localization-overlay.mjs");
 const diff=createRequire(import.meta.url)("diff") as typeof import("diff");
 const app=join(prototype,"app.ts"),zip=join(prototype,"ifc-zip.ts");
 const original=await readFile(app,"utf8"),zipOriginal=await readFile(zip,"utf8");
 const localization=applyZipLocalization(zipOriginal,original),description=sources.get(app)!;
 assert.equal(hash(localization.zip),"1e38df6a7b56afa6e7464173fc1b94a845e1e7b4a01a58d3c803303039fc69f9");
 assert.equal(hash(localization.app),"d6a54937db357ca292bef1080319bd1cac2d5b8be7810184830b679da1514e2f");
 const positions=(next:string)=>{
  const positions=new Set<number>();let cursor=0;
  for(const part of diff.diffLines(original,next)){
   if(part.added){positions.add(cursor);continue;}
   if(part.removed){for(let i=0;i<part.count!;i++)positions.add(cursor+i);}
   cursor+=part.count!;
  }
  return positions;
 };
 const left=positions(description),right=positions(localization.app);
 assert.ok([...left].every(index=>!right.has(index)),"Description and ZIP app hunks overlap");
 const combined=diff.applyPatch(localization.app,diff.createPatch("app.ts",original,description));
 const reverse=diff.applyPatch(description,diff.createPatch("app.ts",original,localization.app));
 assert.ok(typeof combined==="string" && combined===reverse,"overlay composition is not commutative");
 sources.set(app,combined);sources.set(zip,localization.zip);
 console.log(JSON.stringify({zipLocalization:"composed",descriptionTouchedLines:left.size,zipTouchedLines:right.size}));
}
if (process.argv.includes("--description-localization")) {
 assert.ok(process.argv.includes("--zip-localization"),"Description status overlay requires the ZIP-composed v3 app");
 const {applyDescriptionLengthStatus}=await import("./ifc-description-length-status-overlay.mjs");
 const app=join(prototype,"app.ts"),localized=applyDescriptionLengthStatus(sources.get(app)!);
 assert.equal(hash(localized),"6fc99b9f8cc7a3cbdfd73c91d5e33d6b36b99b934af0c11cbe12d815f8fe7f66");
 sources.set(app,localized);
}
if(destination==="--emit-patch"){
 const planPath=resolve(process.argv[3]??""),expected=process.argv[4],name=process.argv[5];
 assert.ok(planPath.startsWith(scratch+sep));assert.match(expected??"",/^[0-9a-f]{64}$/u);assert.ok(name && /^[a-z0-9-]+$/u.test(name));
 const text=await readFile(planPath,"utf8");assert.equal(hash(text),expected,"source plan hash changed");
 const plan=JSON.parse(text) as {tools:{file:string;sha256:string}[];changes:{file:string;from:string;to:string}[]};
 for(const tool of plan.tools) assert.equal(hash(await readFile(join(import.meta.dirname,tool.file),"utf8")),tool.sha256,`tool changed: ${tool.file}`);
 assert.equal(plan.changes.length,sources.size);assert.equal(new Set(plan.changes.map(row=>row.file)).size,sources.size);
 const diff=createRequire(import.meta.url)("diff") as typeof import("diff");let patch="";
 for(const row of plan.changes){
  const file=resolve(row.file),before=await readFile(file,"utf8"),after=sources.get(file);
  assert.ok(after!==undefined,`unexpected source: ${row.file}`);assert.equal(hash(before),row.from,`source preimage changed: ${row.file}`);assert.equal(hash(after),row.to,`source postimage changed: ${row.file}`);
  patch+=diff.createTwoFilesPatch("a/"+row.file,"b/"+row.file,before,after,"","");
 }
 const file=join(scratch,name+".patch");await writeFile(file,patch,{flag:"wx"});
 console.log(JSON.stringify({patch:file,sha256:hash(patch),files:plan.changes.length}));process.exit(0);
}
if(destination==="--source-plan"){
 const name=process.argv[3];assert.ok(name && /^[a-z0-9-]+$/u.test(name));
 const inputs=["ifc-earlier-description-shadow.ts","ifc-earlier-description-owner.patch","ifc-earlier-description-worker.patch","ifc-earlier-description-shell.patch",...(process.argv.includes("--zip-localization")?["ifc-zip-localization-overlay.mjs","ifc-zip-localization-reasons.json"]:[]),...(process.argv.includes("--description-localization")?["ifc-description-length-status-overlay.mjs"]:[])];
 const tools=await Promise.all(inputs.map(async file=>({file,sha256:hash(await readFile(join(import.meta.dirname,file),"utf8"))})));
 const changes=await Promise.all([...sources.entries()].sort(([a],[b])=>a<b?-1:a>b?1:0).map(async ([file,after])=>{
  const before=await readFile(file,"utf8"),expected=pins.get(file)??(file===join(prototype,"ifc-zip.ts")?"0e4019bcfab92c866f5ae1e70f72483b1086e666846cb7fde158bfe38cf87ca1":undefined);
  assert.equal(hash(before),expected,`source preimage ${file}`);
  return {file:relative(process.cwd(),file),from:hash(before),to:hash(after),bytes:Buffer.byteLength(after)};
 }));
 const file=join(scratch,name+".json");await writeFile(file,JSON.stringify({version:1,tools,changes},null,2)+"\n",{flag:"wx"});
 console.log(JSON.stringify({plan:file,sha256:hash(await readFile(file,"utf8")),files:changes.length}));process.exit(0);
}
if(destination==="--typecheck"){
 const ts:typeof import("typescript")=createRequire(import.meta.url)("typescript");
 const options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true};
 const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);
 host.getSourceFile=(name,language,onError,createNew)=>{const text=sources.get(resolve(name));return text===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,text,language,true);};
 const errors=ts.getPreEmitDiagnostics(ts.createProgram([join(prototype,"app.ts"),join(prototype,"edition-worker.ts")],options,host));
 assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:file=>file,getNewLine:()=>"\n"}));
 console.log(JSON.stringify({typecheck:"pass",patched:sources.size}));process.exit(0);
}
assert.ok(resolve(destination).startsWith(scratch+sep));
const build=Bun.build.bind(Bun);
Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"description-shadow",setup(builder){builder.onLoad({filter:/\.ts$/u},({path})=>{const contents=sources.get(resolve(path));return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(path)};});}}]});
try{await import(pathToFileURL(join(prototype,"build.ts")).href);}finally{Bun.build=build;}
