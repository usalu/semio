import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync,writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { basename,dirname,join,relative,resolve,sep } from "node:path";
import { pathToFileURL } from "node:url";

const proto = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const scratch = join(import.meta.dirname,"🗑️generated");
const digest=(data:string)=>createHash("sha256").update(data).digest("hex");
function edit(name:string,pin:string,replacements:[string,string,number?][]) {
 const file=join(proto,name),before=readFileSync(file,"utf8");
 assert.equal(digest(before),pin,file);
 let after=before;
 for(const [old,next,count=1] of replacements){
  assert.equal(after.split(old).length,count+1,old);
  after=after.replaceAll(old,()=>next);
 }
 return {file,before,after};
}
const rows=[
 edit("edition.ts","026b7b425a12e5930bafc002357075e9d2b58606ab95d4a108e5a40f38e34ce0",[
  ["source: string | Blob; original: Blob; preview: boolean;","source: Blob; preview: boolean;"],
  ["source: this.#original, original: this.#original, preview","source: this.#original, preview"],
 ]),
 edit("edition-worker.ts","57144ab060165898b5811a5ad784f018eba4e986215d5aea8f92c48a4582ab02",[
  ['  const source = typeof request.source === "string" ? request.source : await readIfcUtf8(request.source.stream(), request.source.size, { progress: event => progress(event.phase, event.completed, event.total) });\n  if (await request.original.text() !== source) throw new Error("edition.source-mismatch");',
   '  const original = request.source;\n  const source = await readIfcUtf8(original.stream(), original.size, { progress: event => progress(event.phase, event.completed, event.total) });'],
  ["exportEarlierIfcSource(request.original, source,","exportEarlierIfcSource(original, source,",2],
 ]),
];
const changes=new Map(rows.map(row=>[row.file,row.after]));
const require=createRequire(import.meta.url);
const mode=process.argv[2];
if(mode==="--plan"){
 const diff:typeof import("diff")=require("diff");
 const patch=rows.map(({file,before,after})=>diff.createTwoFilesPatch("a/"+relative(process.cwd(),file),"b/"+relative(process.cwd(),file),before,after,"","")).join("");
 const plan=JSON.stringify({version:1,tools:[{file:basename(import.meta.path),sha256:digest(readFileSync(import.meta.path,"utf8"))}],changes:rows.map(({file,before,after})=>({file:relative(process.cwd(),file),from:digest(before),to:digest(after),bytes:Buffer.byteLength(after)}))},null,2)+"\n";
 writeFileSync(join(scratch,"ifc-single-source-worker-final-plan.json"),plan,{flag:"wx"});
 writeFileSync(join(scratch,"ifc-single-source-worker-final.patch"),patch,{flag:"wx"});
 console.log(JSON.stringify({plan:digest(plan),patch:digest(patch),files:rows.length}));
} else if(mode==="--typecheck"){
 const ts:typeof import("typescript")=require("typescript");
 const options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true};
 const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);
 host.getSourceFile=(name,language,onError,createNew)=>{const contents=changes.get(resolve(name));return contents===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,contents,language,true);};
 const errors=ts.getPreEmitDiagnostics(ts.createProgram([join(proto,"app.ts"),join(proto,"edition-worker.ts")],options,host));
 assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:file=>file,getNewLine:()=>"\n"}));
 console.log("The single-source worker candidate passed strict TypeScript.");
} else {
 const overlay={name:"ifc-single-source-worker",setup(builder:Bun.PluginBuilder){builder.onLoad({filter:/\.ts$/u},({path})=>{
  const contents=changes.get(resolve(path));
  return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(path)};
 });}};
 if(mode && resolve(mode).startsWith(scratch+sep)){
  const build=Bun.build.bind(Bun);
  Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),overlay]});
  try{await import(pathToFileURL(join(proto,"build.ts")).href);}finally{Bun.build=build;}
 }else {
  const special = ".*+?^\x24|{}()[]\\";
  const names = [...changes.keys()].map(path=>[...path].map(char=>special.includes(char)?"\\"+char:char).join(""));
  Bun.plugin({name:overlay.name,setup(builder){
   builder.onLoad({filter:new RegExp("^(?:"+names.join("|")+")\x24")},({path})=>({contents:changes.get(resolve(path))!,loader:"ts"}));
  }});
 }
}
