import {resolve,relative} from "node:path";
const {readRustSourceClosureV1}=await import(resolve(process.cwd(),"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const root=process.cwd(),entry="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/🫴️receiving/📜️pair/🦀️.rs",target="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/🫴️receiving/📜️pair/🌱️staged/🦀️.rs";
const rows=await readRustSourceClosureV1([entry],root,[],async path=>Bun.file(path).arrayBuffer().then(bytes=>new Uint8Array(bytes),()=>null),undefined,undefined,false);
if(!rows.some(row=>row.path===target))throw Error("Staged pair birth is not in the admitted source closure");
console.log(`Source census admitted ${rows.length} files including ${relative(root,resolve(root,target))}`);
