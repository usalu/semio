import{createHash}from"node:crypto";
import{validateJsonSchemaSubset}from"/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{buildSourceClosureStdinLoaderV1 as loader}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🟦️.ts";
import schema from"/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🚪️entry/🧬️schema/🔣️.json"with{type:"json"};
const h=(s:string)=>createHash("sha256").update(s).digest("hex"),input="x";
const mk=(l:string)=>({version:1,program:"p",arguments:["--eval",l,"--",h(input)],input,implementation:h(input),loader:h(l),environment:{BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"}});
console.log("real loader",validateJsonSchemaSubset(schema.definitions.Command,mk(loader),schema));
console.log("oversize",validateJsonSchemaSubset(schema.definitions.Command,mk("y".repeat(65537)),schema));
