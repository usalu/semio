import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/",owner=root+"🔨️modules/📐️slot-boundaries/",machine=root+"🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛠️machine-planning/🦀️.rs",plan=owner+"🪵️dowel-plan/🦀️.rs";
const read=async p=>globalThis.dowelJigPrefix?.get(p)??(await Bun.file(p).exists()?await Bun.file(p).text():null),beforeOwner=await read(owner+"🦀️.rs"),beforeMachine=await read(machine);assert.equal(await read(plan),null);
let source=await Bun.file(import.meta.dir+"/wood-dowel-jig-mating-planner.rs").text();
let ownerAfter=beforeOwner+'\n#[path = "🪵️dowel-plan/🦀️.rs"]\npub mod dowel_jig_mating;\n';
let machineAfter=beforeMachine+'\npub use p3d_slot_boundaries::{dowel_pair,dowel_jig_mating};\n';
for(let s of [source,ownerAfter,machineAfter]){let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(s),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,r.stderr.toString())}
export const plannedEdits=[[plan,null,source],[owner+"🦀️.rs",beforeOwner,ownerAfter],[machine,beforeMachine,machineAfter]];
console.log("Dowel neutral planner and boundary re-export staged.");
