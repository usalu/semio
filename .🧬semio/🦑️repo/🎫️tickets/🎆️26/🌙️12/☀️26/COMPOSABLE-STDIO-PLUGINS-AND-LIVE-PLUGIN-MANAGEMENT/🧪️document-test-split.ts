import Parser from "web-tree-sitter";
import {readFileSync,existsSync} from "node:fs";
import {resolve,dirname} from "node:path";
import assert from "node:assert/strict";
const root="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document";
const files=["🗄️document-archive-load/🧪️tests/🎟️original-archive-admission/🦀️.rs","🧪️tests/🚪️public/🦀️.rs","🧪️tests/🚪️public/🎟️admission.rs","🧪️tests/🚪️public/🔀️intent.rs"].map(f=>resolve(root,f));
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load("/Users/ueli/Documents/semio/node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
for(const file of files){const text=readFileSync(file,"utf8"),tree=parser.parse(text);assert(tree&&!tree.rootNode.hasError(),file);for(const match of text.matchAll(/include_str!\("([^"]+)"\)/g))assert(existsSync(resolve(dirname(file),match[1])),match[1]);}
const internal=readFileSync(files[0],"utf8"),admission=readFileSync(files[2],"utf8"),intent=readFileSync(files[3],"utf8");
assert.equal([...internal.matchAll(/#\[test\]/g)].length,2);assert.equal([...admission.matchAll(/#\[test\]/g)].length,4);assert.equal([...intent.matchAll(/#\[test\]/g)].length,2);assert(!admission.includes("cursor.source"));
console.log("PASS public archive test split: syntax, fixture paths and 2 + 4 + 2 law mounts");
