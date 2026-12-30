
extern crate self as semio_plugin;
use worksheet_pin::{SHEETS_DOMAIN, windows::SHEET_GRANULARITY};

#[derive(Debug, PartialEq, Eq)]
enum ArtifactToolPublicationLane { Artifact, Interaction, HostOnly, Presence, Transient }

struct ArtifactToolPublicationContract {
    tool_id: &'static str,
    lanes: &'static [ArtifactToolPublicationLane],
}

trait Editor {
    type Command;
    type Snapshot;
    type Mutation;
    type ConfigMutation;
    type DraftMutation;
}
trait BoundedNativeEditingEditor: Editor {
    const NATIVE_TOOL_IDS: &'static [&'static str];
    const NATIVE_PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract];
    const NATIVE_PAYLOAD_SCHEMA: &'static str;
    fn native_edit_mutations(command: &Self::Command, snapshot: &Self::Snapshot) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault>;
}

struct Sample;
impl Editor for Sample {
    type Command = ();
    type Snapshot = ();
    type Mutation = ();
    type ConfigMutation = ();
    type DraftMutation = ();
}
bounded_native_editing_editor! {
    editor: Sample,
    tools: ["rename-worksheet"],
    payload_schema: "test",
    reduce: |_command, _snapshot| { Ok(Emit::default()) },
    artifact_interaction_tools: ["add-worksheet"],
    host_tools: ["host"],
    transient_tools: ["transient"],
}
bounded_native_editing_editor! {
    editor: LegacyShape,
    tools: ["edit"],
    payload_schema: "test",
    reduce: |_command, _snapshot| { Ok(Emit::default()) },
}
struct LegacyShape;
impl Editor for LegacyShape {
    type Command = ();
    type Snapshot = ();
    type Mutation = ();
    type ConfigMutation = ();
    type DraftMutation = ();
}

#[derive(Debug)]
struct Fault(String);
impl From<&str> for Fault {
    fn from(value: &str) -> Self { Self(value.into()) }
}
#[derive(Default)]
struct Emit<M, C = (), D = ()> {
    artifact_mutations: Vec<M>,
    interaction_writes: Vec<InteractionWrite>,
    lanes: std::marker::PhantomData<(C,D)>,
}
#[derive(Clone)]
struct InteractionTarget { id: String, granularity: String }
struct InteractionWrite { domain: String, targets: Vec<InteractionTarget> }
impl InteractionWrite {
    fn replace(domain: &str, granularity: &str, ids: impl IntoIterator<Item = String>) -> Self {
        Self { domain: domain.into(), targets: ids.into_iter().map(|id| InteractionTarget { id, granularity: granularity.into() }).collect() }
    }
}

mod worksheet_pin {
    pub const SHEETS_DOMAIN: &str = "worksheets";
    pub mod windows { pub const SHEET_GRANULARITY: &str = "worksheet"; }
}
#[derive(Default)]
enum XlsxMutation { InsertSheet(InsertSheet), #[default] Other }
struct InsertSheet { slot: Option<Slot> }
struct Slot { relationship: Relationship, attrs: Vec<Attribute> }
struct Relationship { id: String }
struct Attribute { name: String, value: String }
struct XlsxSnapshot { opc: Opc }
struct Opc(Vec<Relationship>);
impl Opc {
    fn relationships_for(&self, _: &str) -> &[Relationship] { &self.0 }
}
impl XlsxSnapshot {
    fn workbook_part_path(&self) -> Option<String> { Some("xl/workbook.xml".into()) }
}
struct AppOperationContext(&'static str);
impl AppOperationContext {
    fn entity_id(&self, prefix: &str, local: &str) -> Result<String, Fault> {
        Ok(format!("{prefix}-{}-{local}", self.0))
    }
}
enum XlsxEditorCommand { AddWorksheet }
mod workbook_commands {
    use super::*;
    pub fn plan(_: &XlsxSnapshot, _: &XlsxEditorCommand, _: ()) -> Result<Vec<XlsxMutation>, Fault> {
        Ok(vec![XlsxMutation::InsertSheet(InsertSheet { slot: Some(Slot {
            relationship: Relationship { id: "rId1".into() },
            attrs: vec![Attribute { name: "r:id".into(), value: "rId1".into() }],
        }) })])
    }
}

fn main() {
    use ArtifactToolPublicationLane::{Artifact, Interaction};
    assert_eq!(Sample::NATIVE_TOOL_IDS, ["rename-worksheet", "add-worksheet", "host", "transient"]);
    let contracts = Sample::NATIVE_PUBLICATION_CONTRACTS;
    assert_eq!(contracts[1].tool_id, "add-worksheet");
    assert_eq!(contracts[1].lanes, [Artifact, Interaction]);
    assert_eq!(LegacyShape::NATIVE_PUBLICATION_CONTRACTS[0].lanes, [Artifact]);

    let snapshot = XlsxSnapshot { opc: Opc(Vec::new()) };
    let mut write = reduce(&XlsxEditorCommand::AddWorksheet, &snapshot).unwrap();
    assert_eq!(write.interaction_writes.len(), 1);
    assert_eq!(write.interaction_writes[0].targets[0].id, "rId1");
    write.interaction_writes.push(InteractionWrite::replace("cells", "cell", ["rId1".into()]));
    let selected = finalize_sheet_identities(write, &snapshot, &AppOperationContext("alpha")).unwrap();
    let [XlsxMutation::InsertSheet(insert)] = selected.artifact_mutations.as_slice() else { panic!() };
    let slot = insert.slot.as_ref().unwrap();
    assert_eq!(slot.relationship.id, "rId-alpha-worksheet-0");
    assert_eq!(slot.attrs[0].value, slot.relationship.id);
    assert_eq!(selected.interaction_writes[0].targets[0].id, slot.relationship.id);
    assert_eq!(selected.interaction_writes[1].targets[0].id, "rId1");

    let edited = Emit { artifact_mutations: workbook_commands::plan(&snapshot, &XlsxEditorCommand::AddWorksheet, ()).unwrap(), ..Default::default() };
    assert!(finalize_sheet_identities(edited, &snapshot, &AppOperationContext("beta")).unwrap().interaction_writes.is_empty());

    let collision = XlsxSnapshot { opc: Opc(vec![Relationship { id: "rId-alpha-worksheet-0".into() }]) };
    let write = reduce(&XlsxEditorCommand::AddWorksheet, &snapshot).unwrap();
    assert!(finalize_sheet_identities(write, &collision, &AppOperationContext("alpha")).is_err());
    println!("Actual mixed publication macro and worksheet focus source passed");
}
