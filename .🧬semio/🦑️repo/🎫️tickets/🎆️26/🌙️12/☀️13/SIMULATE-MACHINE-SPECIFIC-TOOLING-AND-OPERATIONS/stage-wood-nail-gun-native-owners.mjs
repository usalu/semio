import assert from "node:assert/strict";import {readFile as disk} from "node:fs/promises";
import {boundary} from "./stage-wood-nail-gun-boundary.mjs";import {nativeLaw} from "./stage-wood-nail-gun-boundary-law.mjs";import {replayLaw} from "./stage-wood-nail-gun-replay-law.mjs";
const process="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/",base=process+"🏅️standards/🔖️1/🪆️subsets/✳️any/",inf=base+"🧬️schema/💡️inferences/",out=[];
const read=async p=>globalThis.woodNailGunPrefix?.get(p)??disk(p,"utf8").catch(e=>{if(e.code==="ENOENT")return null;throw e});
async function edit(p,f){const before=await read(p);out.push([p,before,await f(before)])}
const add=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
await edit(process+"🔨️modules/🪚️cut-planning/🦀️.rs",s=>s+'\n#[path = "../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛠️machine-planning/🔨️wood-nail/🦀️.rs"]\npub mod wood_nail_gun_contact;\n');
await edit(inf+"🛠️machine-planning/🔨️wood-nail/🦀️.rs",async s=>{assert.equal(s,null);return await Bun.file(import.meta.dir+"/wood-nail-gun-contact-planner.rs").text()});
await edit(inf+"🛠️machine-planning/🦀️.rs",s=>add(s,"pub use process3d_cut_plans::wood_screw_gun;","pub use process3d_cut_plans::{wood_screw_gun,wood_nail_gun_contact};"));
await edit(inf+"🛠️machine-planning/🪚️cut-shapes/🦀️.rs",s=>s+"\n"+boundary+"\n");
await edit(inf+"🦀️.rs",s=>add(s,"pub use semio_s_artifact_process_process3d_machine_planning::{wood_screw_gun,","pub use semio_s_artifact_process_process3d_machine_planning::{wood_nail_gun_contact,wood_screw_gun,"));
await edit(inf+"🧪️tests/🧫️cases/wood-nail-gun-contact.json",async s=>{assert.equal(s,null);return await Bun.file(import.meta.dir+"/wood-nail-gun-contact.json").text()});
await edit(inf+"🧪️tests/🔬️unit/🌙️biscuit/replay/🦀️.rs",s=>s+"\n"+nativeLaw+"\n"+replayLaw+"\n");
const workshop=base+"✏️editor/📌️panels/🛠️workshop/🧪️tests/🔬️unit/🧩️contributions/🦀️.rs";
const {mountedLaw}=await import("./stage-wood-nail-gun-mounted-law.mjs");await edit(workshop,s=>{const anchor='                let fitted: Option<(&str, &str, fn())> = match &capability.recipe {';const dispatch='                if matches!(&capability.recipe,MeasureRecipe::NailGunContact {..}) {assert_eq!((*catalog_id,machine.id.as_str(),capability.id.as_str()),("wood","nailGun","nail"));nail_gun_requires_two_members_and_current_attestation();table.push(format!("| {catalog_id} | {} | {} | contact witness | ok dedicated mounted law | |",machine.id,capability.id));continue;}\n';return add(s,anchor,dispatch+anchor)+"\n"+mountedLaw+"\n"});
export const plannedEdits=out;assert(!Bun.argv.includes("--apply"));console.log("Nail planner, exact boundary and native laws staged.");
