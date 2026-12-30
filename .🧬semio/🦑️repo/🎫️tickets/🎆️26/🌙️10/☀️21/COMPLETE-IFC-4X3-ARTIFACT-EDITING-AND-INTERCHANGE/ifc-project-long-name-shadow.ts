import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync,writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { basename,dirname,join,relative,resolve,sep } from "node:path";
import { pathToFileURL } from "node:url";

const standards = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards");
const proto = join(standards,"🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const scratch = join(import.meta.dirname,"🗑️generated");
const digest=(data:string)=>createHash("sha256").update(data).digest("hex");
function edit(file:string,pin:string,replacements:[string,string][]) {
 const before=readFileSync(file,"utf8");
 assert.equal(digest(before),pin,file);
 let after=before;
 for(const [old,next] of replacements){
  assert.equal(after.split(old).length,2,old);
  after=after.replace(old,()=>next);
 }
 return {file,before,after};
}
function owner(name:string,subtype:string,entity:string,spatial:string):[string,string][]{
 const helper=name+"SupportsLongName";
 const original=subtype+"("+entity+",\""+spatial+"\")";
 return [
  ["type HistoryEvent=NameEvent|HeaderEvent;","type HistoryEvent=NameEvent|HeaderEvent;\n\n/** 🏛️ Identify project and spatial declarations with an occurrence LongName. */\nexport function "+helper+"(typeName: string): boolean {\n return typeName === \"IFCPROJECT\" || "+subtype+"(typeName, \""+spatial+"\");\n}\n"],
  [original,helper+"("+entity+")"],
 ];
}
const rows=[
 edit(join(standards,"4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts"),"59bf840faf6e0e5e8ed4a29c9bbd791b34c42e9ae8427cf0c2e75771203c7db3",owner("ifc4","ifc4IsSubtype","entity.name","IFCSPATIALELEMENT")),
 edit(join(standards,"🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts"),"60d74e52993e2563ba46ea8ed0bef71a47bb62798c26b931d522e1eb57796788",owner("ifc2x3","ifc2x3IsSubtype","entity.typeName","IFCSPATIALSTRUCTUREELEMENT")),
 edit(join(proto,"edition-worker.ts"),"1243794edb55c9bbf99ae4af5461cb7d194c2d183fb8bff82ac44ef662d8f03c",[
  ["import { Ifc4NameOwner }","import { Ifc4NameOwner, ifc4SupportsLongName }"],
  ["import { Ifc2x3NameOwner }","import { Ifc2x3NameOwner, ifc2x3SupportsLongName }"],
  ['ifc4IsSubtype(entity.name, "IFCSPATIALELEMENT")','ifc4SupportsLongName(entity.name)'],
  ['ifc2x3IsSubtype(entity.typeName, "IFCSPATIALSTRUCTUREELEMENT")','ifc2x3SupportsLongName(entity.typeName)'],
 ]),
];
const changes=new Map(rows.map(row=>[row.file,row.after]));
const require=createRequire(import.meta.url);
const mode=process.argv[2];
if(mode==="--plan"){
 const diff:typeof import("diff")=require("diff");
 const patch=rows.map(({file,before,after})=>diff.createTwoFilesPatch("a/"+relative(process.cwd(),file),"b/"+relative(process.cwd(),file),before,after,"","")).join("");
 const plan=JSON.stringify({version:1,tools:[{file:basename(import.meta.path),sha256:digest(readFileSync(import.meta.path,"utf8"))}],changes:rows.map(({file,before,after})=>({file:relative(process.cwd(),file),from:digest(before),to:digest(after),bytes:Buffer.byteLength(after)}))},null,2)+"\n";
 writeFileSync(join(scratch,"ifc-project-long-name-final-plan.json"),plan,{flag:"wx"});
 writeFileSync(join(scratch,"ifc-project-long-name-final.patch"),patch,{flag:"wx"});
 console.log(JSON.stringify({plan:digest(plan),patch:digest(patch),files:rows.length}));
} else if(mode==="--typecheck"){
 const ts:typeof import("typescript")=require("typescript");
 const options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true};
 const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);
 host.getSourceFile=(name,language,onError,createNew)=>{const contents=changes.get(resolve(name));return contents===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,contents,language,true);};
 const errors=ts.getPreEmitDiagnostics(ts.createProgram([join(proto,"app.ts"),join(proto,"edition-worker.ts")],options,host));
 assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:file=>file,getNewLine:()=>"\n"}));
 console.log("The project LongName candidate passed strict TypeScript.");
} else {
 const overlay={name:"ifc-project-long-name",setup(builder:Bun.PluginBuilder){builder.onLoad({filter:/\.ts$/u},({path})=>{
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
