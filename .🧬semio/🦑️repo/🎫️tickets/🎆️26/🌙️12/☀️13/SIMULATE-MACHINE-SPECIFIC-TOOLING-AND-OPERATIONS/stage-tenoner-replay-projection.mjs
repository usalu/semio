import assert from "node:assert/strict";
const inf="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/",out=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
async function edit(part,fn){let p=inf+part,b=globalThis.tenonerCenteredPrefix?.get(p)??await Bun.file(p).text();out.push([p,b,fn(b)])}
await edit("🌳tree/🦀️.rs",s=>once(s,"    FloorSawCrosscut,","    FloorSawCrosscut,\n    TenonerCentered,"));
await edit("🦀️.rs",s=>{let a=s.split("\n").find(x=>x.startsWith("pub use evaluation::{")&&x.includes("floor_saw_placement_at"));assert(a);s=once(s,a,a.replace("floor_saw_placement_at,","tenoner_placement_at,floor_saw_placement_at,"));return once(s,"//#endregion 🔖️CapabilityValidation",`/// 🪚️ Applies tenoner stock rules to the certified member axes.
pub fn tenoner_rule_context(plan:&tenoner::Plan)->ValidationContext{
 let [lo,hi]=plan.stock;ValidationContext{stock_width:hi[1]-lo[1],stock_depth:hi[0]-lo[0],stock_height:hi[2]-lo[2],placement:None}
}
`+"//#endregion 🔖️CapabilityValidation")});
for(const [p,,a] of out){let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(a),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}
export const plannedEdits=out;console.log("Tenoner shared selected-end proof and tree projection staged.");
