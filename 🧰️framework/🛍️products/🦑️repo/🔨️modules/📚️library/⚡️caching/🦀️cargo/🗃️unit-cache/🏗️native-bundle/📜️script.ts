import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {TranspilerV1,runtimeBundleV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🔬️source/🟦️.ts";
import { refuseCachingV1 } from "../../../📖️texts/🟦️.ts";
import {closureSourceLoaderV1} from "../../../🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts";

const entry=process.argv[2];
if(!entry||process.argv.length!==3)throw refuseCachingV1("invalid","cargo.one-sealed-wrapper-entry-required");
const result=await runtimeBundleV1({entrypoints:[entry],target:"runtime",format:"esm",plugins:[{name:"sealed-physical-origin",setup(build){
 build.onLoad({filter:/\.[cm]?[jt]sx?$/u},async args=>{const loader=closureSourceLoaderV1(args.path),contents=new TranspilerV1({loader,target:"runtime",...loader==="jsx"||loader==="tsx"?{jsxRuntime:"automatic-development" as const}:{},define:{"import.meta.semioPhysicalSourceURL":JSON.stringify(pathToFileURL(args.path).href)}}).transformSync(await readFile(args.path,"utf8"));return{contents,loader:"js"};});
}}]});
if(!result.success||result.outputs.length!==1)throw refuseCachingV1("failed","cargo.sealed-wrapper-bundle-refused",{logs:result.logs.map(row=>row.message).join("; ")});
process.stdout.write(Buffer.from(await result.outputs[0]!.bytes()));
