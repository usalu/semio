/** 🧪 Check the authored mutation roster against enum, exhaustive law and oracle catalog. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
const base="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/";
const paths=[base+"🧬️schema/🧬️mutations/🦀️.rs",base+"🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs",base+"🔮️oracles/🔣️.json"];
const [source,test,json]=await Promise.all(paths.map(p=>Bun.file(p).text()));
const block=source.split("pub enum XlsxMutation {")[1].split("\n}")[0];
const variants=Array.from(block.matchAll(/^    ([A-Z][A-Za-z0-9]*)\(/gm),m=>m[1]);
const names=variants.map(v=>v.replace(/([a-z0-9])([A-Z])/g,"$1-$2").toLowerCase());
const literal=source.match(/pub const KINDS: &\[&str\] = &\[([^\]]*)\];/)?.[1];assert(literal);const roster=Array.from(literal.matchAll(/"([^"]+)"/g),m=>m[1]);
const law=test.split("async fn kinds_match_enum_and_catalog()")[1].split("//#endregion")[0];const matchBlock=law.split("fn kind_of(")[1].split("    let samples = [")[0];const samples=law.split("    let samples = [")[1].split("    ];")[0];
for(const v of variants){assert(matchBlock.includes("XlsxMutation::"+v+"("),"missing match "+v);assert(samples.includes("XlsxMutation::"+v+"("),"missing sample "+v)}
assert.deepEqual(roster,names);assert.deepEqual(JSON.parse(json).mutationCatalogs[0].kinds,names);
for(let i=0;i<paths.length;i++)console.log(createHash("sha256").update([source,test,json][i]).digest("hex"),paths[i]);
console.log(names.length+" enum variants agree with roster, exhaustive law samples and oracle catalog; source proof does not compile Rust.");
