/** 🧰 Shares the exact STEP splice while keeping each IFC edition's entry point. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
const four=resolve(root,"../../..","4️⃣4","🪆️subsets","✳️any","🚪️io","material-replace-source.ts");
const two=resolve(root,"../../..","🔖️2x3","🪆️subsets","🧱️base","🚪️io","🪟️details","material-replace-source.ts");
const shared=join(root,"🚪️io","earlier-material-source.ts");
const replace=(s:string,before:string,after:string)=>{
  assert.equal(s.split(before).length,2,before);
  return s.replace(before,()=>after);
};
const closure=(source:string)=>source.split("\n").slice(4).join("\n");
const localPath=(file:string)=>relative(process.cwd(),file).replaceAll("\\","/");
const moduleLocation=(file:string)=>{
  const path=relative(resolve(file,".."),shared).replaceAll("\\","/");
  return path.startsWith(".")?path:"./"+path;
};
const wrapper=(location:string,edition:"IFC4"|"IFC2X3")=>`/** 🪶 Binds the single-occurrence material source splice to the ${edition} edition. */
import {earlierMaterialSource} from "${location}";

export const {materialReplacementSpans,materialReplacementSpan,materialReplacementSource}=earlierMaterialSource("${edition}");
`;

export function composeEarlierMaterialSource(sourcePlan:readonly {file:string;before:string|null;after:string;bytes:number}[],updates:Map<string,string>){
  const before=readFileSync(four,"utf8"),second=updates.get(two);
  assert.equal(digest(before),"e50ee2850e1a208eb47753b6aa5daa4e739cae52101f1b9f1d353991cc14aa3c");
  assert.ok(second&&!existsSync(two)&&!existsSync(shared));
  assert.equal(closure(before),closure(second).replace('value!=="IFC2X3"','value!=="IFC4"'));
  let source=before.replace(/^\/\*\*[^\n]*\n/u,"/** 🪶 Verifies and splices one-reference material updates in earlier IFC STEP files. */\n").replaceAll("../../../../🔖️4x3/🪆️subsets/✳️any/🚪️io/","./");
  source=replace(source,
    "export async function materialReplacementSpans(source:string,addresses:readonly Address[],options:Options)",
    'async function materialReplacementSpansFor(edition:"IFC4"|"IFC2X3",source:string,addresses:readonly Address[],options:Options)');
  source=replace(source,'value!=="IFC4"',"value!==edition");
  const footer=source.indexOf("/** 🔒 Plan one reference replacement for owner preflight.");
  assert.ok(footer>0);
  source=source.slice(0,footer)+`/** 🔒 Creates a source planner bound to the owning IFC edition. */
export function earlierMaterialSource(edition:"IFC4"|"IFC2X3"){
  const materialReplacementSpans=(source:string,addresses:readonly Address[],options:Options)=>materialReplacementSpansFor(edition,source,addresses,options);
  const materialReplacementSpan=async(source:string,address:Address,options:Options)=>(await materialReplacementSpans(source,[address],options))[0]!;
  const materialReplacementSource=async(source:string,address:Address,options:Options)=>{
    const edit=await materialReplacementSpan(source,address,options);
    return source.slice(0,edit.start)+edit.text+source.slice(edit.end);
  };
  return {materialReplacementSpans,materialReplacementSpan,materialReplacementSource};
}
`;
  const plan=sourcePlan.filter(item=>resolve(item.file)!==two);
  assert.equal(plan.length,sourcePlan.length-1);
  for(const [file,original,after] of [
    [four,digest(before),wrapper(moduleLocation(four),"IFC4")],
    [two,null,wrapper(moduleLocation(two),"IFC2X3")],
    [shared,null,source],
  ] as const){
    updates.set(file,after);
    plan.push({file:localPath(file),before:original,after:digest(after),bytes:Buffer.byteLength(after)});
  }
  return plan;
}
