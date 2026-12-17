import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const edits=[];
const once=(text,a,b)=>{assert(a);assert.equal(text.split(a).length,2,"anchor: "+a);return text.replace(a,b)};
async function edit(file,fn){const path=root+file,before=await readFile(path,"utf8"),after=fn(before);assert.notEqual(before,after);edits.push([path,before,after]);}
await edit("🎮️commands/🪜️step/🦀️.rs",t=>once(t,"/// ➕️ The emit that inserts `step`",`/// 🚚️ Moves exactly one selected live member by a world-axis offset.
pub mod move_member {
    use super::*;
    use semio_s_artifact_process_process3d_inferences::move_member_bounds_at;
    use semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "move-member")]
    pub struct MoveMember { pub offset: [f64; 3] }

    /// 🎯️ Checks the selected revision and its translated bounds before inserting the step.
    pub fn handle(payload: &MoveMember, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        use semio_s_artifact_process_process3d_kit::piece_actions::{is_piece, target_object};
        let invalid = || Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.member.move"), ctx.labels().member_move_invalid.as_str().to_owned());
        let [selected] = ctx.interaction.ids.as_slice() else { return Err(invalid()); };
        let input = target_object(selected);
        if !is_piece(doc.snapshot, input) { return Err(invalid()); }
        let step = ProcessStep { id: next_step_id(doc.snapshot), label: ctx.labels().move_member.as_str().to_owned(), input: input.to_owned(),
            enabled: true, origin: None, measure: ProcessMeasure::MoveMember { offset: payload.offset } };
        let cursor = insert_step_index(doc.snapshot, &step, cfg.snapshot.resolved_up_to);
        let scene = process_working_scene_from_snapshot(doc.snapshot);
        move_member_bounds_at(&scene, cursor, &step.input, payload.offset).map_err(|_| invalid())?;
        insert_step_emit(doc.snapshot, cfg.snapshot, step)
    }
}

/// ➕️ The emit that inserts \`step\``));
await edit("🦀️.rs",t=>{
 t=once(t,"move_step, place_member, remove_selected_step","move_step, place_member, move_member, remove_selected_step");
 t=once(t,'        "placeMember" as "place-member" => place_member::PlaceMember,','        "placeMember" as "place-member" => place_member::PlaceMember,\n        "moveMember" as "move-member" => move_member::MoveMember,');
 t=once(t,'"addRoutedPass" | "placeMember" =>','"addRoutedPass" | "placeMember" | "moveMember" =>');
 const cmd='.mutation_command("placeMember", LocalizedLabel::native("Place Member", "Bauteil platzieren"), "document")';
 t=once(t,cmd,cmd+'\n            .mutation_command("moveMember", LocalizedLabel::native("Move Member", "Bauteil verschieben"), "document")');
 const arg='            .command_args("placeMember", vec![';
 t=once(t,arg,'            .command_args("moveMember", vec![ActionArgDef::vector("offset", LocalizedLabel::native("World Offset", "Weltversatz"), 3).required()])\n'+arg);
 const describe='            .action_describe("placeMember",';
 t=once(t,describe,'            .action_describe("moveMember", LocalizedLabel::native("Moves one selected live member by a world-axis offset in metres.", "Verschiebt ein ausgewähltes aktuelles Bauteil um einen Weltachsenversatz in Metern."))\n'+describe);
 return t;
});
await edit("🧵️retained-commands/🦀️.rs",t=>{
 t=once(t,'    "placeMember",','    "placeMember",\n    "moveMember",');
 const row='        semio_plugin::ArtifactToolPublicationContract { tool_id: "placeMember", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },';
 return once(t,row,row+'\n        semio_plugin::ArtifactToolPublicationContract { tool_id: "moveMember", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },');
});
await edit("🪟️editor-impl/🦀️.rs",t=>once(t,'            "placeMember" => {',`            "moveMember" => {
                let offset = vec3_field("offset")
                    .filter(|value| value.iter().all(|v| v.is_finite()) && value.iter().any(|v| *v != 0.0))
                    .ok_or_else(|| process3d_action_fault(action, "requires a finite nonzero world-axis offset"))?;
                Ok(Process3dCommand::MoveMember(move_member::MoveMember { offset }))
            }
            "placeMember" => {`));
for(const [path,,after] of edits){
 const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
 assert.equal(r.exitCode,0,path+" "+r.stderr.toString());
}
if(Bun.argv.includes("--apply")) { const {writeFile} = await import("node:fs/promises"); for(const [path,before] of edits) assert.equal(await readFile(path,"utf8"),before,path); for(const [path,before,after] of edits){assert.equal(await readFile(path,"utf8"),before,path);await writeFile(path,after);} }
console.log((Bun.argv.includes("--apply") ? "Published" : "Verified prospective") + " MoveMember authoring in " + edits.length + " Rust files");
