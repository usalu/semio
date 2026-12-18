import {readFile} from "node:fs/promises";
const file="🌎️hub/Cargo.lock",text=await readFile(file,"utf8"),blocks=text.split(/(?=^\[\[package\]\]$)/m);
for(const name of ["semio-framework-value-native-decoding","semio-framework-value-native-decoding-retirement","semio-framework-value-control-physical"]){const rows=blocks.filter(block=>block.startsWith(`[[package]]\nname = "${name}"\n`));console.log(JSON.stringify({name,count:rows.length,blocks:rows}));}
for(const p of ["🧰️framework/🔨️modules/🌱️value/🛬️decode/📦️packages/🦀️rust/Cargo.toml","🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/📦️packages/🦀️rust/Cargo.toml","🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/📦️packages/🦀️rust/Cargo.toml"]){console.log(p+"\n"+await readFile(p,"utf8"));}
