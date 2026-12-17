import assert from "node:assert/strict";
import {resolve} from "node:path";
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const {generatedTargetNameV1}=await import(resolve(library+"🏗️build/📸️snapshot/🎯️source/🧬️generated/🟨️.mjs"));
const registry="🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎮️registry/📚️registry-record/🦀️.rs";
const source=await Bun.file(registry).text();
const releases=JSON.parse(source.match(/const RENDERERS: &\[&str\] = &(\[[^\n]*\]);/u)?.[1]??"null");
assert.deepEqual(releases,["react","wgpu-wasm","wgpu-native"]);
const start=source.indexOf("pub fn playground_target("), end=source.indexOf("\n}\n",start);
assert(start>=0&&end>start);
const generated=process.argv[2];
const rustc=process.env.SEMIO_PLACEMENT_RUSTC??Bun.which("rustc");
assert(rustc);
const tool=[
    source.slice(start,end+2),
    "use std::io::{self,BufRead};",
    "fn main(){ for row in io::stdin().lock().lines(){let row=row.unwrap();let (variant,renderer)=row.split_once(' ').unwrap(); println!(\"{}\",playground_target(variant,renderer).unwrap());} }",
].join("\n");
const build=Bun.spawnSync([rustc,"--edition","2024","-o",generated,"-"],{stdin:Buffer.from(tool),stdout:"pipe",stderr:"pipe"});
assert.equal(build.exitCode,0,build.stderr.toString());
const rows=await Bun.file("✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json").json();
assert(rows.length>150);
assert.equal(new Set(rows.map(row=>row.variant)).size,rows.length);
const all=rows.flatMap(row=>releases.map(renderer=>({variant:row.variant,renderer})));
const launch=Bun.spawnSync([generated],{stdin:Buffer.from(all.map(({variant,renderer})=>variant+" "+renderer).join("\n")+"\n"),stdout:"pipe",stderr:"pipe"});
assert.equal(launch.exitCode,0,launch.stderr.toString());
const expected=all.map(({variant,renderer})=>{
    const route=renderer==="wgpu-wasm"?"wgpu":renderer==="wgpu-native"?"native":renderer;
    return generatedTargetNameV1(route==="native"?"run-native":"dev",{variant,renderer:route,transport:route,profile:"prototype"});
});
assert.deepEqual(launch.stdout.toString().trimEnd().split("\n"),expected);
console.log("Dashboard’s Rust launcher and the graph target-name contract agree for "+all.length+" renderer routes across "+rows.length+" published Dev variants.");
