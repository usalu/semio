import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync,writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { basename,dirname,join,relative,resolve,sep } from "node:path";
import { pathToFileURL } from "node:url";

const proto = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const scratch = join(import.meta.dirname,"🗑️generated");
const digest=(data:string)=>createHash("sha256").update(data).digest("hex");
const file=join(proto,"app.ts");
const before=readFileSync(file,"utf8");
assert.equal(digest(before),"3d2ae1c8d71aed50b8f6afb964463c2b7508f71294cc498a49478529f4cd5f3f");
function replace(source:string,target:string,replacement:string){
 assert.equal(source.split(target).length,2,target);
 return source.replace(target,()=>replacement);
}
let after=replace(before,
 'const textFields = new Map<string, TextField>([["NAME", "name"], ["DESCRIPTION", "description"], ["OBJECTTYPE", "objectType"], ["TAG", "tag"]]);',
 'const textFields = new Map<string, TextField>([["NAME", "name"], ["DESCRIPTION", "description"], ["OBJECTTYPE", "objectType"], ["TAG", "tag"], ["LONGNAME", "longName"]]);');
after=replace(after,
 '      if (!key || declaration.derived || !value || (value.kind !== "string" && !(declaration.optional && value.kind === "unset"))) continue;\n      fields.set(key,',
 '      if (!key || declaration.derived || !value || (value.kind !== "string" && !(declaration.optional && value.kind === "unset"))) continue;\n      if (key === "longName" && (item.complex?.length || (item.name !== "IFCPROJECT" && !ifcIsSubtype(item.name, "IFCSPATIALELEMENT")) ||\n          !declaration.optional || declaration.typeExpr.kind !== "named" || declaration.typeExpr.name !== "IFCLABEL" ||\n          attributes.some((candidate, other) => other !== index && candidate.name.toUpperCase() === "LONGNAME"))) continue;\n      fields.set(key,');
after=replace(after,
 '  const slot = selected?.fields.get(field.value as TextField);\n  if (!current || !selected || !slot || (value.kind === "unset" && !slot.optional)) return;',
 '  const key = field.value as TextField;\n  const slot = selected?.fields.get(key);\n  if (!current || !selected || !slot || (value.kind === "unset" && !slot.optional)) return;');
after=replace(after,
 'const change = await source.session.edit({ kind: field.value === "longName" ? "setLongName" : field.value === "tag" ? "setTag" : field.value === "objectType" ? "setObjectType" : field.value === "description" ? "setDescription" : "set",',
 'const change = await source.session.edit({ kind: key === "longName" ? "setLongName" : key === "tag" ? "setTag" : key === "objectType" ? "setObjectType" : key === "description" ? "setDescription" : "set",');
after=replace(after,
 '    if (value.kind === "string") await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, domain, value), control, "validate-field");',
 '    if (value.kind === "string") {\n      try { await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, domain, value), control, "validate-field"); }\n      catch (failure) {\n        if (key === "longName" && failure instanceof Error && (failure.message === "ifc-domain-unicode" || failure.message === "ifc-domain-width")) throw new Error("ifc.long-name.invalid", { cause: failure });\n        throw failure;\n      }\n    }');
const rows=[{file,before,after}];
const changes=new Map(rows.map(row=>[row.file,row.after]));
const require=createRequire(import.meta.url);
const mode=process.argv[2];
if(mode==="--plan"){
 const diff:typeof import("diff")=require("diff");
 const patch=rows.map(({file,before,after})=>diff.createTwoFilesPatch("a/"+relative(process.cwd(),file),"b/"+relative(process.cwd(),file),before,after,"","")).join("");
 const plan=JSON.stringify({version:1,tools:[{file:basename(import.meta.path),sha256:digest(readFileSync(import.meta.path,"utf8"))}],changes:rows.map(({file,before,after})=>({file:relative(process.cwd(),file),from:digest(before),to:digest(after),bytes:Buffer.byteLength(after)}))},null,2)+"\n";
 writeFileSync(join(scratch,"ifc4x3-long-name-final-plan.json"),plan,{flag:"wx"});
 writeFileSync(join(scratch,"ifc4x3-long-name-final.patch"),patch,{flag:"wx"});
 console.log(JSON.stringify({plan:digest(plan),patch:digest(patch),files:rows.length}));
} else if(mode==="--typecheck"){
 const ts:typeof import("typescript")=require("typescript");
 const options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,skipLibCheck:true,strict:true,noEmit:true};
 const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);
 host.getSourceFile=(name,language,onError,createNew)=>{const contents=changes.get(resolve(name));return contents===undefined?read(name,language,onError,createNew):ts.createSourceFile(name,contents,language,true);};
 const errors=ts.getPreEmitDiagnostics(ts.createProgram([join(proto,"app.ts"),join(proto,"edition-worker.ts")],options,host));
 assert.equal(errors.length,0,ts.formatDiagnosticsWithColorAndContext(errors,{getCurrentDirectory:process.cwd,getCanonicalFileName:file=>file,getNewLine:()=>"\n"}));
 console.log("The IFC4.3 LongName candidate passed strict TypeScript.");
} else {
 const overlay={name:"ifc4x3-long-name",setup(builder:Bun.PluginBuilder){builder.onLoad({filter:/\.ts$/u},({path})=>{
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
