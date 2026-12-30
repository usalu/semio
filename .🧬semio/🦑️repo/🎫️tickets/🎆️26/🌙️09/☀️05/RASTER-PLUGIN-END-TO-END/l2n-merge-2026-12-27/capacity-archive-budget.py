import sys,re
R=sys.argv[1]
def sub(p,old,new,count=1):
    s=open(p).read(); assert s.count(old)==count,(p[-70:],old[:80],s.count(old)); open(p,'w').write(s.replace(old,new))
M=R+"/🧰️framework/🛍️products/💻️os/🔨️modules/"
F=R+"/🧰️framework/🔨️modules/"

sub(M+"📡️spr/🧵️channel/📦️archive/🧬️schema/🦀️.rs","""/// 🪪️ Full artifact identity carried by a recursive document archive""","""/// 🧯️ The share of the archive limit held back from ordinary edits, so a full document can still be trimmed, undone and saved.
pub const DOCUMENT_ARCHIVE_RESERVE_SHARE: usize = 8;
/// 🤏️ An edit up to this many history bytes (a deletion, a rename) may use half of the reserve.
pub const DOCUMENT_ARCHIVE_SMALL_EDIT_BYTES: usize = 4_096;

thread_local! {
    static DOCUMENT_ARCHIVE_LIMIT: std::cell::Cell<usize> = const { std::cell::Cell::new(DOCUMENT_ARCHIVE_MAXIMUM_BYTES) };
    static DOCUMENT_ARCHIVE_COUNTED: std::cell::Cell<u64> = const { std::cell::Cell::new(u64::MAX) };
}

/// 🎚️ Lowers the archive limit edits are admitted against.
pub fn limit_document_archive_extent(bytes: usize) {
    DOCUMENT_ARCHIVE_LIMIT.with(|limit| limit.set(bytes.min(DOCUMENT_ARCHIVE_MAXIMUM_BYTES)));
}

/// 📊️ How much of the room for ordinary edits the archive holds, in percent.
pub fn document_archive_full_percent() -> u32 {
    let limit = DOCUMENT_ARCHIVE_LIMIT.with(std::cell::Cell::get);
    let room = (limit - limit / DOCUMENT_ARCHIVE_RESERVE_SHARE).max(1);
    u32::try_from((document_archive_extent() as u128 * 100 / room as u128).min(100)).unwrap_or(100)
}

/// 🚪️ Counts the history bytes of the edit of `operation` once, or refuses it when the archive could then no longer be opened
/// again with room left to work in. A later turn of an admitted operation stays admitted.
pub fn admit_document_archive_growth(operation: u64, bytes: usize) -> bool {
    if DOCUMENT_ARCHIVE_COUNTED.with(std::cell::Cell::get) == operation {
        return true;
    }
    let limit = DOCUMENT_ARCHIVE_LIMIT.with(std::cell::Cell::get);
    let reserve = limit / DOCUMENT_ARCHIVE_RESERVE_SHARE;
    let ceiling = if bytes <= DOCUMENT_ARCHIVE_SMALL_EDIT_BYTES { limit - reserve / 2 } else { limit - reserve };
    if document_archive_extent().saturating_add(bytes) > ceiling {
        return false;
    }
    grow_document_archive_extent(bytes);
    DOCUMENT_ARCHIVE_COUNTED.with(|counted| counted.set(operation));
    true
}

/// 🪪️ Full artifact identity carried by a recursive document archive""")

sub(M+"📡️spr/🧵️channel/🦀️.rs","record_document_archive_extent, grow_document_archive_extent};","record_document_archive_extent, grow_document_archive_extent, limit_document_archive_extent, document_archive_full_percent, admit_document_archive_growth};")
s=open(M+"📡️spr/🦀️.rs").read()
assert len(re.findall(r'\bgrow_document_archive_extent\b',s))==1
s=re.sub(r'\bgrow_document_archive_extent\b','grow_document_archive_extent, limit_document_archive_extent, document_archive_full_percent, admit_document_archive_growth',s)
open(M+"📡️spr/🦀️.rs",'w').write(s)

sub(M+"🏪️store/🎮️one-item/🦀️.rs","""    fn for_rows(rows: usize) -> Result<Self, VcsError> {""","""    /// ⚖️ The history bytes `mutations` add to the saved archive: each syncable operation and its inverse. Images are counted
    /// by the app that admits them.
    pub fn history_growth<'a, P, M: Mutation<P> + protocol::OpBinary + 'a>(mutations: impl IntoIterator<Item = &'a M>) -> Result<usize, VcsError> {
        let mut bytes = 0usize;
        for mutation in mutations {
            if mutation.sync_bounded() {
                let operation = mutation.encode_op().map_err(|error| VcsError::Serialize(error.to_string()))?.len();
                bytes = bytes.saturating_add((operation + ARTIFACT_STORE_ENVELOPE_HEADER_BYTES).saturating_mul(2));
            }
        }
        Ok(bytes)
    }

    fn for_rows(rows: usize) -> Result<Self, VcsError> {""")

U=M+"🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs"
sub(U,"""                    if let Err(error) = store::os_store::one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<A::Snapshot, A::Mutation>(emit.artifact_mutation_iter()) {
                        return Err(error.into_fault().into());
                    }
""","""                    if let Err(error) = store::os_store::one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<A::Snapshot, A::Mutation>(emit.artifact_mutation_iter()) {
                        return Err(error.into_fault().into());
                    }
                    let growth = store::os_store::one_item::ArtifactStoreOneItemFootprint::history_growth::<A::Snapshot, A::Mutation>(emit.artifact_mutation_iter()).map_err(|error| error.into_fault())?;
                    if !protocol::admit_document_archive_growth(mounted.operation.operation.0, growth) {
                        return Err(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("document.archive-full"), "the document is as large as it can be saved and opened again").into());
                    }
""")

H=M+"🔌️plugin/🧵️instance/🖼️render/📥️staging/📜️history-view/🦀️.rs"
sub(H,"history_full_percent: self.stores.store.history_full_percent(),","history_full_percent: self.stores.store.history_full_percent().max(semio_os_kernel::document_archive_full_percent()),")

en="This document is full: saved, it could not be opened again. This change was not made; deleting layers, undo, saving and exporting still work."
de="Dieses Dokument ist voll: gespeichert ließe es sich nicht mehr öffnen. Diese Änderung wurde nicht vorgenommen; Ebenen löschen, Rückgängig, Speichern und Exportieren gehen weiterhin."
K=F+"🎠️kernel/📜️history/🦀️.rs"
s=open(K).read()
m=re.search(r'FRAMEWORK_FAULT_NOTICE_LABELS: \[\(&str, &str, &str\); (\d+)\] = \[\n',s)
assert m
s=s[:m.start(1)]+str(int(m[1])+1)+s[m.end(1):]
i=s.index('    ("app.command.unsupported",')
s=s[:i]+f'    ("document.archive-full", "{en}", "{de}"),\n'+s[i:]
open(K,'w').write(s)
T=F+"🎠️kernel/🏷️notice-labels/🟦️.ts"
s=open(T).read()
i=s.index('  { code: "app.command.unsupported",')
s=s[:i]+f'  {{ code: "document.archive-full", en: "{en}", de: "{de}" }},\n'+s[i:]
open(T,'w').write(s)

I=R+"/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️import-rebase/🦀️.rs"
s=open(I).read().rstrip("\n")
s+='''

/// ✍️ Dispatches `command_id` with `args` and settles it; false when it was refused.
async fn full_edit(app: &mut context::RasterAppFixture, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, command_id: &str, args: Vec<(&str, String)>) -> bool {
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_raster_app().id }, command_id: command_id.into() };
    let args = semio_framework_value::DslValue::Object(args.into_iter().map(|(key, value)| (key.to_string(), semio_framework_value::DslValue::String(value))).collect());
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, Some(args), None, &meta, identity, app.1.cx(), raster_mounted_owner_policy().close).await.is_ok();
    admitted && semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, raster_mounted_owner_policy(), identity, app.1.cx()).await.is_ok()
}

/// 🧯️ A document at its archive limit warns before it is full, refuses the next ordinary edit without touching what is saved,
/// still deletes, undoes and saves, and reopens as what was saved last.
#[semio_framework_async_macros::async_test]
async fn a_full_document_refuses_edits_and_still_deletes_undoes_saves_and_reopens() {
    use semio_plugin::PluginApp;
    use semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer;
    let mut identity = rebase_identity();
    let mut app = context::app().await;
    context::dispatch(&mut app, RasterCommand::AddLayer(AddLayer { kind: "pixel".into() })).await;
    let snapshot = app.snapshot().expect("the live document");
    let layer_id = semio_s_artifact_raster_raster_model::layer_node_id(&snapshot.layers[0]).to_owned();
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
    semio_os_kernel::limit_document_archive_extent(semio_os_kernel::document_archive_extent() + 64_000);
    let mut accepted = 0;
    let refused = loop {
        let name = format!("{accepted:n>3000}");
        let before = app.0.stores.store.content_revision_now();
        if !full_edit(&mut app, &mut identity, "patchLayer", vec![("layerId", layer_id.clone()), ("field", "name".into()), ("value", name)]).await {
            break app.0.stores.store.content_revision_now() == before;
        }
        accepted += 1;
        assert!(accepted < 100, "the limit refuses an edit");
    };
    assert!(refused, "the refused edit left the document as it was");
    assert!(accepted > 2 && semio_os_kernel::document_archive_full_percent() >= 80, "the person is warned before the refusal: {accepted} edits");
    assert!(full_edit(&mut app, &mut identity, "deleteLayer", vec![("layerId", layer_id)]).await, "a full document still deletes");
    context::history(&mut app, "undo").await;
    let saved = app.snapshot().expect("the saved document");
    let files = store::os_store::text_format::print_document_pack(app.0.stores.store.envelope()).await.expect("a full document still saves");
    semio_os_kernel::limit_document_archive_extent(semio_os_kernel::DOCUMENT_ARCHIVE_MAXIMUM_BYTES);
    drop(app);
    let mut reopened = context::app().await;
    semio_plugin::artifact_app_laws::load_document(&mut reopened.0, &files, &mut identity, reopened.1.cx()).await.expect("reopen");
    let read = reopened.snapshot().expect("the reopened document");
    assert!(read == saved, "the reopened document is the last saved one");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(saved);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(read);
}
'''
open(I,'w').write(s)
