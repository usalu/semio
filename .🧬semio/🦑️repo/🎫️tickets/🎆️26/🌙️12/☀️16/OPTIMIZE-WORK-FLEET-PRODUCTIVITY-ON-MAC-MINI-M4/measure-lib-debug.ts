import {readRustSourceClosureV1,rustSourceCountsV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {readLimitsFileV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/📁️inventory/🟦️.ts";
import {resolve,relative,dirname} from "node:path";
const root="/Users/ueli/Documents/semio",m=process.argv[2],entry=resolve(root,dirname(m),process.argv[3]);
const read=async(p:string)=>readLimitsFileV1(root,relative(root,p),1<<26);
const inputs=await readRustSourceClosureV1([entry],root,process.env.CFG?process.env.CFG.split(","):[],read,{manifestDirectory:resolve(root,dirname(m)),generated:()=>undefined,compilerGenerated:()=>{}});
const c=rustSourceCountsV1(inputs);console.log(JSON.stringify(c));
if(process.env.LIST)for(const i of inputs.sort((a,b)=>b.activeLines-a.activeLines))console.log(i.activeLines,i.bytes,i.path);
