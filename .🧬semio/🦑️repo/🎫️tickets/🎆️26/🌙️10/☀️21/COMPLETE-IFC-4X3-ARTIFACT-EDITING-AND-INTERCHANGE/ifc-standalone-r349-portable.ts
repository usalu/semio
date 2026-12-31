/** 🧰 Separates new IFC4 depth input from trusted source-token history. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {app,prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io");
const ownerPath=resolve(directory,"name-owner.ts");
const exactUnitPath=resolve(directory,"exact-project-length.ts");
const change=(source:string,before:string,after:string,count=1)=>{
  assert.equal(source.split(before).length-1,count,before);
  return source.replaceAll(before,()=>after);
};
const publicPrefix=" async prepareColumnDepth(revision:string,request:{product:bigint;value:string},control:PrivateLabelControl){";
const validation="if(!/^(?:\\d+\\.\\d*|\\d*\\.\\d+)(?:[Ee][+-]?\\d+)?$/.test(request.value)||request.value.length>128||!Number.isFinite(Number(request.value))||Number(request.value)<=0||this.#source===undefined)throw Error(\"ifc.depth.value\");";
const normalize=String.raw`function columnDepthLexeme(input:string):string{
 if(typeof input!=="string"||input.length>128||!/^\+?(?:\d+\.\d*|\.\d+)(?:[Ee][+-]?\d+)?(?![\s\S])/.test(input))throw Error("ifc.depth.value");
 const value=Number(input);
 if(!Number.isFinite(value)||value<=0)throw Error("ifc.depth.value");
 return input.replace(/^(\+?)\./,(_prefix,sign:string)=>sign+"0.");
}
`;
let source=readFileSync(ownerPath,"utf8");
source=change(source,"const railDecimalEqual=",normalize+"const railDecimalEqual=");
source=change(source,publicPrefix+"this.#check(revision);"+validation,
  publicPrefix+'return this.#prepareColumnDepth(revision,request.product,columnDepthLexeme(request.value),control)}\n'+
  ' async #prepareColumnDepth(revision:string,product:bigint,value:string,control:PrivateLabelControl){this.#check(revision);if(this.#source===undefined)throw Error("ifc.depth.source");');
const publicStart=source.indexOf(" async setColumnDepth("),publicEnd=source.indexOf(" async #applyDepth(",publicStart);
assert.ok(publicStart>=0&&publicEnd>publicStart);
const set=source.slice(publicStart,publicEnd);
source=source.slice(0,publicStart)+change(set.slice(0,set.indexOf("const captured=")),"this.#check(revision);"+validation,"this.#check(revision);const value=columnDepthLexeme(request.value);if(this.#source===undefined)throw Error(\"ifc.depth.source\");")+
  change(set.slice(set.indexOf("const captured=")),"request.value","value",3)+source.slice(publicEnd);
const stageStart=source.indexOf(" async #prepareColumnDepth("),stageEnd=source.indexOf(" async commitColumnDepth(",stageStart);
assert.ok(stageStart>=0&&stageEnd>stageStart);
const stage=change(change(source.slice(stageStart,stageEnd),"request.product","product",2),"request.value","value",3);
source=source.slice(0,stageStart)+stage+source.slice(stageEnd);
source=change(source,'this.prepareColumnDepth(revision,{product:event.product,value:direction==="undo"?event.before:event.after},control)',
  'this.#prepareColumnDepth(revision,event.product,direction==="undo"?event.before:event.after,control)');
const exact=change(readFileSync(exactUnitPath,"utf8"),"maxNumericCodeUnits:64,","maxNumericCodeUnits:4096,");
export const updates=new Map([[ownerPath,source],[exactUnitPath,exact]]);
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:sha(readFileSync(file,"utf8")),after:sha(text),bytes:Buffer.byteLength(text)}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-column-decimal-history",updates,plan,planFile:"ifc-standalone-r349-plan.json",
});
