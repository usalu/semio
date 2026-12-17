import {lstat,readFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {withExistingCheckoutExtentV1,requireCheckoutExtentV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const origin=resolve("."),root=process.argv[2],digest=process.argv[3];
if(!root||!digest)throw Error("Expected held checkout root and full digest");
const authority="📋️project.json";
const manifest=JSON.parse(await readFile(join(root,authority),"utf8"));
const owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher";
const module=owner+"/📦️packages/🐹️go";
const moduleFile=join(root,module,"go.mod");
const taxonomy=manifest.metadata.semio.taxonomy;
const selection={version:1,entries:[
 {path:module,kind:"directory",required:true},
 {path:owner+"/🧪️tests",kind:"directory",required:false},
 {path:authority,kind:"file",required:true},
 {path:taxonomy,kind:"file",required:true},
 {path:"go.work",kind:"file",required:false},
 {path:"go.work.sum",kind:"file",required:false},
]} as const;
const present=async(base:string,name:string)=>lstat(join(base,name)).then(facts=>facts.isFile(),error=>{if(error.code==="ENOENT")return false;throw error;});
const started=performance.now();
const result=await withExistingCheckoutExtentV1(origin,root,digest,selection,AbortSignal.timeout(10000),async extent=>{
 const admitted=performance.now();
 const checked=await requireCheckoutExtentV1(extent);
 return {digest:checked.digest,entries:checked.entries.length,initialMilliseconds:Math.round(admitted-started),recheckMilliseconds:Math.round(performance.now()-admitted)};
});
console.log(JSON.stringify({retainedExtent:result??null,goWork:{live:await present(origin,"go.work"),held:await present(root,"go.work")},modulePresent:(await lstat(moduleFile)).isFile()}));
if(!result)process.exitCode=75;
