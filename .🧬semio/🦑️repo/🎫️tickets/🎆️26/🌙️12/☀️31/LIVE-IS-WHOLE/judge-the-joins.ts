/** ⚖️ Asks the settling pass's own judge about joins that were only observed, and then the TypeScript checker, one file at a time, for names the joined text uses but neither declares nor imports, and names it exports twice. Reads only. Usage, from the checkout root: bun judge-the-joins.ts <folder with N.base, N.live, N.save, list.json> */
import {readFileSync} from "node:fs";
import * as ts from "typescript";
import {settleVerdictV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/⚖️settle/🟦️.ts";
import {settleDefinitionsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/⚖️settle/🔬️parser/🟦️.ts";
const folder=process.argv[2]!,ignoreText=readFileSync(".gitignore","utf8");
const faults=(path:string,text:string):string[]=>{
  const options:ts.CompilerOptions={noEmit:true,noResolve:true,target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,jsx:ts.JsxEmit.Preserve,allowImportingTsExtensions:true},host=ts.createCompilerHost(options),name=path.endsWith("x")?"/one.tsx":"/one.ts",own=host.getSourceFile.bind(host);
  host.getSourceFile=(file,...rest)=>file===name?ts.createSourceFile(name,text,ts.ScriptTarget.ESNext,true):own(file,...rest);
  const program=ts.createProgram([name],options,host);
  return program.getSemanticDiagnostics(program.getSourceFile(name)).filter(row=>[2300,2304,2323,2484,2552].includes(row.code)).map(row=>`${row.code} ${ts.flattenDiagnosticMessageText(row.messageText," ")}`);
};
for(const[index,path]of JSON.parse(readFileSync(`${folder}/list.json`,"utf8")) as [number,string][]){
  const read=(side:string)=>new Uint8Array(readFileSync(`${folder}/${index}.${side}`)),verdict=settleVerdictV1({path,base:read("base"),live:read("live"),save:read("save"),ageMs:3_600_000,ignoreText},settleDefinitionsV1);
  let found="";
  if(verdict.merged&&/\.tsx?$/u.test(path)){const before=new Set(["live","save"].flatMap(side=>faults(path,Buffer.from(read(side)).toString("utf8"))));found=[...new Set(faults(path,Buffer.from(verdict.merged).toString("utf8")))].filter(row=>!before.has(row)).join(" ; ")||"no new fault";}
  console.log(index,verdict.verdict,verdict.reason,"|",found,"|",path.split("/").slice(-3).join("/"));
}
