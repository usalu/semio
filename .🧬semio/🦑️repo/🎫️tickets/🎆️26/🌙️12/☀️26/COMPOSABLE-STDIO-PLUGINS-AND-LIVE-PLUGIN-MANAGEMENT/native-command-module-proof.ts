import assert from "node:assert/strict";
import { readFile, readdir, stat } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";
const workspace=fileURLToPath(new URL("../../../../../../../",import.meta.url));
const exchange=join(workspace,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange");
const replay=join(workspace,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/📬️kernel-replay-client/🦀️.rs");
const source=await readFile(join(exchange,"🦀️.rs"),"utf8"), client=await readFile(replay,"utf8");
assert(!source.includes("command_page_source"));
for(const marker of ["pub mod native_transaction", "settle_guest_blobs", "client.exchange_commands(instance_id, commands)"]) assert(source.includes(marker),marker);
for(const marker of ["CommandEnvelopeSet::try_new()", "CommandBatch::try_new(", "CommandBatchDriver::new(", "KernelRequest::ExchangeCommands", "CloseRejectedCommandBuild"]) assert(client.includes(marker),marker);
async function scan(dir:string){for(const entry of await readdir(dir,{withFileTypes:true})){const path=join(dir,entry.name);if(entry.isDirectory())await scan(path);else if(path.endsWith(".rs")){const text=await readFile(path,"utf8");for(const m of text.matchAll(/#\[path\s*=\s*"([^"]+)"\]/gu)){const target=resolve(dirname(path),m[1]!);assert((await stat(target)).isFile(),target)}}}}
await scan(exchange);
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(join(workspace,"node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));for(const text of [source,client])assert(!parser.parse(text)?.rootNode.hasError());
console.log("PASS ProgramBridge literal module paths, command ownership source seams and Rust syntax");
