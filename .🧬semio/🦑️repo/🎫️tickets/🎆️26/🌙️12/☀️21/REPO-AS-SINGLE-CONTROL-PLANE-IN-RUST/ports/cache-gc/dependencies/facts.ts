/** 🔎️ What protects each dependency generation of this checkout, read without changing anything. */
import {readFileSync,readdirSync,existsSync,statSync} from "node:fs";
import {join} from "node:path";
import {dependencyGenerationsInUseV1,inspectDependencyGenerationCollectionV1,readDeadDependencyGenerationsV1,readDependencyBindingFactsV1,readDependencyPointersV1,readHeldDependencyGenerationsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection/🟦️.ts";

const store=process.argv[2]!,keys=readdirSync(join(store,"j")).filter(name=>/^[a-f0-9]{20}$/u.test(name)).sort();
const pointers=readDependencyPointersV1(store),bindings=readDependencyBindingFactsV1(store),held=readHeldDependencyGenerationsV1(store,undefined,true),used=dependencyGenerationsInUseV1(keys);
const receipts=Object.fromEntries(keys.map(key=>{const file=join(store,"j",key,"bindings.json");if(!existsSync(file))return[key,null];const receipt=JSON.parse(readFileSync(file,"utf8"));return[key,{scope:receipt.scope,generation:receipt.generation,at:statSync(file).mtime.toISOString()}];}));
process.stdout.write(JSON.stringify({keys,receipts,pointers,bindings,held,used:used&&[...used],dead:bindings?readDeadDependencyGenerationsV1(store,bindings.consumers):null,plan:inspectDependencyGenerationCollectionV1(store)}));
