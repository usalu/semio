import {readFile} from "node:fs/promises";
const text=await readFile("🌎️hub/Cargo.lock","utf8");
const blocks=text.split(/(?=^\[\[package\]\]$)/m),name="semio-framework-value-native-decoding-retirement",matches=blocks.filter(block=>block.startsWith(`[[package]]\nname = "${name}"\n`));
console.log(JSON.stringify({packages:matches.length,edges:text.split(` "${name}",`).length-1,block:matches[0]}));
