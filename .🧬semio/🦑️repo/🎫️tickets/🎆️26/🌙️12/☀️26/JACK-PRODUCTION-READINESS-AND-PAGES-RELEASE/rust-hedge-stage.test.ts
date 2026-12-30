import assert from "node:assert/strict";
import {plugin} from "bun";
import {dirname,resolve} from "node:path";

const owner=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/🚦️gate/🏇️hedge/🟦️.ts"),staged=resolve(import.meta.dirname,"🗑️generated","oc","tree","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/🚦️gate/🏇️hedge/🟦️.ts");
let mapped=0;
plugin({name:"Rust hedge staged custody",setup(builder){
 builder.onResolve({filter:/🏇️hedge\/🟦️\.ts$/u},({path,importer})=>{
  if(resolve(dirname(importer),path)===owner){mapped++;return {path:staged};}
 });
}});
await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/🧪️tests/🏇️hedge/🟦️.ts"));
assert(mapped>0,"Existing hedge suite did not load the staged owner");
await import(resolve(import.meta.dirname,"🗑️generated","oc","tree","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/🧪️tests/🏇️hedge/overlay-custody.test.ts"));
