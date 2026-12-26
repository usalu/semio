import sys, os
root = sys.argv[1] + "/"
F = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
C = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/"
def sub(p, old, new):
    s = open(root + p).read()
    assert s.count(old) == 1, (p, old[:70], s.count(old))
    open(root + p, "w").write(s.replace(old, new))
def append(p, text):
    s = open(root + p).read().rstrip("\n")
    open(root + p, "w").write(s + "\n" + text)

sub(F + "🏇️mounted-owner/🦀️.rs", "/// 🪜️ Covers only demands larger than a fresh close batch", '''/// 🧱️ What a turn does with an indivisible piece that did not move under its share: grant it, leave it to the next turn or
/// give it up, since no turn can ever pay it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PieceGrant {
    Granted(RetainedCloneGrant),
    NextTurn,
    TooLarge,
}

/// 🧱️ The grant of a piece that asks for `demand` under the share `loan` of a turn that may give `ceiling`. A `fresh` turn
/// has spent nothing: the piece is granted alone, and one that asks for more than such a turn gives can never be paid.
pub fn piece_grant(loan: RetainedCloneGrant, demand: RetirementDemand, ceiling: RetainedCloneGrant, fresh: bool) -> PieceGrant {
    let exceeds = |grant: RetainedCloneGrant| demand.copy_bytes > grant.maximum_copy_bytes || demand.capacity_bytes > grant.maximum_capacity_bytes || demand.release_bytes > grant.maximum_release_bytes || demand.depth > grant.maximum_depth;
    if exceeds(ceiling) {
        return if fresh { PieceGrant::TooLarge } else { PieceGrant::NextTurn };
    }
    let covered = if exceeds(loan) { covering_grant(loan, demand, ceiling) } else if fresh { ceiling } else { return PieceGrant::NextTurn };
    PieceGrant::Granted(covered)
}

/// 🪜️ Covers only demands larger than a fresh close batch''')

append(F + "🏇️mounted-owner/🧪️tests/🦀️.rs", '''
#[test]
fn a_piece_larger_than_its_share_is_granted_alone_and_one_above_every_grant_is_given_up() {
    use super::{piece_grant, PieceGrant};
    let grant = |bytes: usize| semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: bytes, maximum_capacity_bytes: bytes, maximum_release_bytes: bytes, maximum_depth: 8 };
    let asks = |bytes: usize| semio_framework_value::RetirementDemand { capacity_bytes: bytes, ..Default::default() };
    let (share, turn) = (grant(1_024), grant(8_192));
    let PieceGrant::Granted(covered) = piece_grant(share, asks(3_000), turn, false) else { panic!("a piece the turn can give is granted") };
    assert_eq!((covered.maximum_capacity_bytes, covered.maximum_copy_bytes), (4_096, 1_024));
    assert_eq!(piece_grant(share, asks(512), turn, false), PieceGrant::NextTurn);
    assert_eq!(piece_grant(share, asks(512), turn, true), PieceGrant::Granted(turn));
    assert_eq!(piece_grant(share, asks(9_000), turn, false), PieceGrant::NextTurn);
    assert_eq!(piece_grant(share, asks(9_000), turn, true), PieceGrant::TooLarge);
}
''')

G = F + "🧵️instance/🧾️typed-operations/📥️staging/🪆️child-group/🦀️.rs"
sub(G, "use semio_plugin_instance_docs::docs_instance_root::typed_operation_document_is_fresh;", "use semio_plugin_instance_docs::docs_instance_root::typed_operation_document_is_fresh;\nuse semio_plugin_retained_command_operation::typed_operation::note_publication_wait;")
sub(G, '''    pub async fn publish_mounted_owned_child_operation_unit(''', '''    /// 🧱️ The step the private child group stands at and what its next piece asks for, as far as its owner quotes it.
    fn private_child_group_piece(&mut self,operation:u64,actor:&semio_framework_value::SharedUtf8,body:usize)->Result<(&'static str,RetirementDemand),Fault>{
        let capacity=|bytes:usize|RetirementDemand{capacity_bytes:bytes,..Default::default()};
        let refused=|error:ValueError|plugin_sdk_fault(error.into_message());
        let graph=self.child_composition.composition.ownership_graph_mut();
        let children=&self.child_composition.children;
        let Some(owner)=self.child_composition.private_child_groups.get(operation)else{return Ok(("the private child group is gone",Default::default()))};
        let Some(group)=owner.publication.as_ref()else{return Ok(("the private child group's identity and parent batch",Default::default()))};
        if !group.inputs_ready(){
            let envelope=self.stores.store.envelope();let dialect=envelope.dialect.as_ref().ok_or_else(||plugin_sdk_fault("private group requires its parent's original declared dialect"))?;
            return Ok(("the private child group's inputs",capacity(group.next_input_capacity_byte_demand(children,&envelope.id,dialect,actor).map_err(refused)?)));
        }
        if !group.openings_ready(){return Ok(("the private child group's openings",group.next_open_retirement_demands(body).map_err(refused)?))}
        let Some(receipts)=owner.receipts.as_ref()else{return Ok(("the private child group's receipts",capacity(MountedGroupMemberReceipts::frame_birth_bytes())))};
        if let Some(index)=receipts.receipt_index(){if group.prepared_publication(index).is_some()||group.genesis_only(index){
            return Ok(("a private child group receipt",RetirementDemand{capacity_bytes:receipts.next_capacity_byte_demand(group,actor).map_err(refused)?,release_bytes:receipts.next_release_byte_demand(group,actor).map_err(refused)?,..Default::default()}));
        }}
        if !group.publications_ready(){return Ok(("a private child group publication",capacity(group.next_publication_capacity_byte_demand(&*self.stores.store,children)?)))}
        if !group.ready(graph){return Ok(("the private child group's projection, view entries or ownership graph",group.next_graph_demands(graph,children)?))}
        if !receipts.final_ready(){return Ok(("the private child group's final receipt",RetirementDemand{capacity_bytes:receipts.next_final_capacity_byte_demand(group.group_id()).map_err(refused)?,release_bytes:receipts.next_final_release_byte_demand(),..Default::default()}))}
        Ok(("the private child group's command row",Default::default()))
    }

    pub async fn publish_mounted_owned_child_operation_unit(''')
sub(G, '''        if step.progress()!=Default::default(){mounted.publication_progress=mounted.publication_progress.saturating_add(1);}''', '''        let step=if step.progress()!=Default::default()||matches!(step,RetainedCloneStep::Complete(_)){step}else{
            let (cause,demand)=self.private_child_group_piece(operation,&mounted.meta.actor,remaining.maximum_copy_bytes)?;
            note_publication_wait(mounted.operation.operation.0,cause,[demand.capacity_bytes as u64,demand.release_bytes as u64,demand.copy_bytes as u64]);
            let ceiling=cx.retained_grant();
            match semio_plugin_mounted_owner::piece_grant(remaining,demand,ceiling,cx.retained_progress()==Default::default()){
                semio_plugin_mounted_owner::PieceGrant::Granted(covered)=>match self.advance_private_child_group(mounted,cx,covered){Ok(step)=>step,Err(failure)=>{self.child_composition.private_child_groups.get_mut(operation).unwrap().closing=true;mounted.cancellation_lease.as_ref().unwrap().cancel();return Err(failure);}},
                semio_plugin_mounted_owner::PieceGrant::NextTurn=>step,
                semio_plugin_mounted_owner::PieceGrant::TooLarge=>{
                    let fault=plugin_sdk_fault(format!("{cause} asks for {} capacity, {} release and {} copy bytes, more than a whole turn grants ({}, {}, {})",demand.capacity_bytes,demand.release_bytes,demand.copy_bytes,ceiling.maximum_capacity_bytes,ceiling.maximum_release_bytes,ceiling.maximum_copy_bytes));
                    self.child_composition.private_child_groups.get_mut(operation).unwrap().closing=true;mounted.terminal_fault=Some(ArtifactBoundedToolFault::from_fault(&fault));mounted.cancellation_lease.as_ref().unwrap().cancel();return Err(fault.into());
                }
            }
        };
        if step.progress()!=Default::default(){mounted.publication_progress=mounted.publication_progress.saturating_add(1);}''')

append(C + "📥️json-import/🦀️.rs", '''
/// 🗃️ LAW: a full copy of the document imports at any size the editor exports, each object as it was and in its order;
/// `serde_json` counts the file independently.
#[semio_framework_async_macros::async_test]
async fn a_full_copy_imports_at_every_size() {
    for count in [100, 500, 1000] {
        with_editor(async |editor| {
            let file = crowded(count);
            let parsed: serde_json::Value = serde_json::from_slice(&file).unwrap();
            assert_eq!(parsed["models"][0]["semioModel"]["elements"].as_array().unwrap().len(), count);
            let before = editor.shape().await;
            editor.import(&file);
            let after = editor.shape().await;
            assert_eq!(after.len(), before.len() + count, "{count} objects arrive whole");
            let expected = house_objects();
            for (at, object) in after[before.len()..].iter().enumerate() {
                assert_eq!(look(object), expected[at % expected.len()], "object {at} of {count}");
            }
        })
        .await;
    }
}
''')

append(C + "🧩️suites/📥️import-progress/🦀️.rs", '''
#[path = "../../🗃️large-edits/🦀️.rs"]
mod large_edits;
''')
os.makedirs(root + C + "🗃️large-edits", exist_ok=True)
open(root + C + "🗃️large-edits/🦀️.rs", "w").write('''//! 🗃️ Laws of everyday edits over five hundred objects of one shared model: each publishes whole through the private child group.

use super::*;

const HOUSE: &str = include_str!("../../../🧪️tests/🧫️fixtures/🏠️house-modelspace/🔣️.json");

/// 🧩️ One inline import of forty copies of the house's shape objects, small enough for one command.
fn portion(round: usize) -> String {
    let mut file: serde_json::Value = serde_json::from_str(HOUSE).unwrap();
    let mut model = file["models"][0].clone();
    let originals = model["semioModel"]["elements"].as_array().unwrap().clone();
    let elements = model["semioModel"]["elements"].as_array_mut().unwrap();
    elements.clear();
    for at in 0..40 {
        let mut copy = originals[at % originals.len()].clone();
        copy["id"] = serde_json::Value::String(format!("object-{round}-{at}"));
        elements.push(copy);
    }
    for (key, value) in file.as_object_mut().unwrap() {
        if value.is_array() {
            *value = if key == "models" { serde_json::Value::Array(vec![model.clone()]) } else { serde_json::Value::Array(Vec::new()) };
        }
    }
    file.to_string()
}

async fn run(app: &mut CadFixtureApp, command: CadCommand) {
    dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the edit runs");
    settle(app).await;
}

#[semio_framework_async_macros::async_test]
async fn move_property_duplicate_and_delete_run_over_five_hundred_objects() {
    let mut app = new_app().await;
    let held = pane_objects(&app, CadPaneId::Shape).await.len();
    for round in 0..13 {
        run(&mut app, CadCommand::ImportCadFile(import_cad_file::ImportCadFile { name: "model.json".into(), payload: portion(round) })).await;
    }
    let objects = pane_objects(&app, CadPaneId::Shape).await;
    assert_eq!(objects.len(), held + 520);
    let ids: Vec<String> = objects.iter().map(|object| object.id.clone()).collect();
    run(&mut app, CadCommand::TranslateSelection(translate_selection::TranslateSelection { object_ids: ids.clone(), dx: 1.0, dy: 0.0, dz: 0.0 })).await;
    let moved = pane_objects(&app, CadPaneId::Shape).await;
    assert!(moved.iter().zip(&objects).all(|(after, before)| (after.origin[0] - before.origin[0] - 1.0).abs() < 1e-9), "every object moved once");
    run(&mut app, command_from_action("patchSelection", Some(&json!({ "objectIds": ids, "field": "visible", "value": "false" })))).await;
    assert!(pane_objects(&app, CadPaneId::Shape).await.iter().all(|object| !object.visible), "every object took the property");
    run(&mut app, command_from_action("duplicateObject", Some(&json!({ "objectId": ids[0] })))).await;
    assert_eq!(pane_objects(&app, CadPaneId::Shape).await.len(), held + 521);
    run(&mut app, command_from_action("deleteObject", Some(&json!({ "objectId": ids[1] })))).await;
    assert_eq!(pane_objects(&app, CadPaneId::Shape).await.len(), held + 520);
    close(&mut app);
}
''')
