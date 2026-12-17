import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
const path="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs";
const before=await readFile(path,"utf8");
const once=(s,a,b)=>{
    assert(a);
    assert.equal(s.split(a).length,2,a);
    return s.replace(a,()=>b);
};
let after=before;
for(const pattern of ["let stock = if matches!(measure,","if matches!(capability.recipe, MeasureRecipe::SpotWeld","ProcessMeasure::RoutedPass { .. } | ProcessMeasure::ShearSheet"]){
    const line=after.split("\n").find(x=>x.includes(pattern)&&x.includes("HollowChiselMortise"));
    const prefix=pattern.includes("capability.recipe")?"MeasureRecipe::":"ProcessMeasure::";
    const anchor=" | "+prefix+"BiscuitJoinerSlot { .. }";
    const additions=["CncRouterSlotRoute","WallChaserTwinKerf"].filter(name=>!line.includes(prefix+name));
    after=once(after,line,once(line,anchor,anchor+additions.map(name=>" | "+prefix+name+" { .. }").join("")));
}
const routed="        ProcessMeasure::RoutedPass { diameter, depth, .. } => Some([*diameter, *diameter, *depth]),";
after=once(after,routed,routed+"\n        ProcessMeasure::CncRouterSlotRoute { width, length, depth, flute_length, stroke, .. } =>\n            (*length > *width && *depth <= *flute_length && *depth <= *stroke).then_some([*length, *width, *depth]),");
const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
assert.equal(fmt.exitCode,0,fmt.stderr.toString());
assert.equal(await readFile(path,"utf8"),before);
await writeFile(path,after);
assert.equal(await readFile(path,"utf8"),after);
console.log("Restored CNC Router Slot and Wall Chaser coverage on their specialized placement and preview routes.");
