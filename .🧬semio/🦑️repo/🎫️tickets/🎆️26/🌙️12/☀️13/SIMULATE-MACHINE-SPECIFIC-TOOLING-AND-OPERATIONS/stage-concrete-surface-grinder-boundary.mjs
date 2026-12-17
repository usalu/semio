import assert from "node:assert/strict";
import { readFile as liveRead } from "node:fs/promises";
import { resolve } from "node:path";

const artifact="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const inference=artifact+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences";
const cut=artifact+"/🔨️modules/🪚️cut-planning", planning=inference+"/🛠️machine-planning";
const plannedEdits=[];
function splice(value,anchor,replacement) {
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
}
async function edit(path,patch) {
    const before=globalThis.surfaceGrindPrefix?.get(path)??await liveRead(path,"utf8");
    plannedEdits.push([path,before,patch(before)]);
}
function add(path,before){
    assert(!globalThis.surfaceGrindPrefix?.has(path));
    plannedEdits.push([path,null,before]);
}
add(cut+"/🪨️surface-grind/🦀️.rs",await liveRead(import.meta.dir+"/concrete-surface-grinder-planner.rs","utf8"));
await edit(cut+"/🦀️.rs",s=>splice(s,"pub mod hollow_chisel_mortiser;","pub mod hollow_chisel_mortiser;\n#[path = \"🪨️surface-grind/🦀️.rs\"]\npub mod concrete_surface_grinder;"));
const boundary=await liveRead(import.meta.dir+"/concrete-surface-grinder-boundary.rs","utf8");
await edit(planning+"/🦀️.rs",s=>splice(s,"pub use process3d_cut_plans::hollow_chisel_mortiser;","pub use process3d_cut_plans::hollow_chisel_mortiser;\npub use process3d_cut_plans::concrete_surface_grinder;\npub mod concrete_surface_grinder_boundary {\n"+boundary+"\n}"));
for(const [path,before,value] of plannedEdits){assert(Buffer.byteLength(resolve(path))<=256,path);if(before===null)assert(!(await Bun.file(path).exists()),path);const fmt=Bun.spawnSync([process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt"),"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString())}
export {plannedEdits};
console.log("Surface grinder planner and exact capsule boundary staged; native gate pending.");
