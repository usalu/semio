/** 🖨️ Reads what a `repo typecheck` run printed, without the land gate or a test runner behind it: the compile gate of change sets loads this file, and through the sidecars so does every build command.
 * @see ../🟦️.ts
 * @see ../../🔬️typecheck/📖️texts/🔣️.json */
import typecheckTexts from "../../🔬️typecheck/📖️texts/🔣️.json" with {type:"json"};
import {readTypecheckPolicyV1,validateTypecheckDocumentV1,type TypecheckResultV1} from "../../🔬️typecheck/🟦️.ts";

const NUMBER=new Set(["line","column","files","importers","elsewhere","seconds","errors","drift","found","expected"]);
const templateOf=(template:string):RegExp=>new RegExp("^"+template.replace(/[.*+?^$()|[\]\\]/gu,"\\$&").replace(/\{(\w+)\}/gu,(_,name:string)=>NUMBER.has(name)?`(?<${name}>\\d+(?:\\.\\d+)?)`:`(?<${name}>.+?)`)+"$","u");
const forms=(key:string):RegExp[]=>Object.values((typecheckTexts.messages as Record<string,Record<string,string>>)[key]!).map(templateOf);
const ROW={error:forms("row.error"),undeclared:forms("row.drift.undeclared"),phantom:forms("row.drift.phantom"),arity:forms("row.drift.arity"),passed:forms("totals.passed"),failed:forms("totals.failed")};
const match=(line:string,patterns:readonly RegExp[]):Record<string,string>|undefined=>{for(const pattern of patterns){const found=pattern.exec(line);if(found?.groups!==undefined)return {...found.groups};}return undefined;};

/** 🔬️ Reads the printed result of a `repo typecheck` run (the rows and the totals line of either language, as the command renders them) back into its closed result; `undefined` when the totals line is missing or the result does not satisfy its schema. The tail a worker returns is the last part of its output, so rows cut off at the head are not read: the totals carry the counts. */
export function parseTypecheckTailV1(tail:string):TypecheckResultV1|undefined{
 const limits=readTypecheckPolicyV1(),diagnostics:TypecheckResultV1["diagnostics"][number][]=[],drift:TypecheckResultV1["drift"][number][]=[];let totals:{status:"passed"|"failed";values:Record<string,string>}|undefined;
 const scriptOf=(declaration:string):string=>{const extension=limits.declarationExtensions.find(candidate=>declaration.endsWith(candidate));return extension===undefined?declaration:declaration.slice(0,declaration.length-extension.length)+limits.scriptExtensions[0]!;};
 for(const line of tail.split("\n").map(text=>text.trimEnd())){
  const error=match(line,ROW.error),undeclared=match(line,ROW.undeclared),phantom=match(line,ROW.phantom),arity=match(line,ROW.arity),passed=match(line,ROW.passed),failed=match(line,ROW.failed);
  if(error)diagnostics.push({file:error.file!,line:Number(error.line),column:Number(error.column),code:error.code!,message:error.message!,checked:true});
  else if(undeclared)drift.push({declaration:undeclared.declaration!,script:scriptOf(undeclared.declaration!),kind:"undeclared",name:undeclared.name!});
  else if(phantom)drift.push({declaration:phantom.declaration!,script:phantom.script!,kind:"phantom",name:phantom.name!});
  else if(arity)drift.push({declaration:arity.declaration!,script:arity.script!,kind:"arity",name:arity.name!,found:arity.found!,expected:arity.expected!});
  else if(passed)totals={status:"passed",values:passed};
  else if(failed)totals={status:"failed",values:failed};
 }
 if(totals===undefined)return undefined;
 const number=(name:string):number=>Number(totals!.values[name]??0),result:TypecheckResultV1={version:1,status:totals.status,seconds:number("seconds"),files:number("files"),importers:number("importers"),truncated:false,errors:number("errors"),elsewhere:number("elsewhere"),drift,diagnostics};
 return validateTypecheckDocumentV1("Result",result).length?undefined:result;
}

/** 🧮️ Whether the totals line of a type check was printed, in either language. */
export const typecheckTotalsPrintedV1=(tail:string):boolean=>tail.split("\n").some(line=>match(line.trimEnd(),ROW.passed)!==undefined||match(line.trimEnd(),ROW.failed)!==undefined);
