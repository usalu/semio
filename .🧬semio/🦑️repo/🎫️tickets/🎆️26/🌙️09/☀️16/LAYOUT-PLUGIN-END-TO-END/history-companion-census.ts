import {resolve,dirname} from "node:path";
const root=process.cwd(),entry=resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/🧪️tests/🧿️companion/🦀️.rs"),manifest=resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/🧪️tests/🧿️companion/📦️packages/🦀️rust/Cargo.toml");
const {readRustSourceClosureV1}=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const rows=await readRustSourceClosureV1([entry],root,["test"],async path=>Bun.file(path).arrayBuffer().then(value=>new Uint8Array(value),()=>null),{manifestDirectory:dirname(manifest),generated:()=>{}},undefined,false);
console.log(JSON.stringify({files:rows.length,bytes:rows.reduce((n,row)=>n+row.bytes,0),lines:rows.reduce((n,row)=>n+row.activeLines,0),test:rows.some(row=>row.path.endsWith("🗂️file/🧪️tests/🦀️.rs"))}));
