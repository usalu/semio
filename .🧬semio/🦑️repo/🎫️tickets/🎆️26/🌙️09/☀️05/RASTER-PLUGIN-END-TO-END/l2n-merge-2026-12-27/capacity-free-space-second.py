import sys,os
R=sys.argv[1]
S=R+"/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/"
def sub(p,old,new):
    s=open(p).read(); assert s.count(old)==1,(p[-60:],old[:60],s.count(old)); open(p,'w').write(s.replace(old,new))
os.makedirs(S+"🧹️free-space",exist_ok=True)
open(S+"🧹️free-space/🦀️.rs","w").write('''//! 🧹️ Free up space: the current document as a new start, with how many undo steps and how many bytes that gives up. Nothing
//! is applied here. The caller asks first, offers a full export, and loads `files` as one document replacement, which is all
//! or nothing.
use super::*;
use semio_os_vcs::io::binary::genesis::ArtifactGenesisProducer;

/// 🧾️ What freeing would give up and gain, and the document it would leave.
pub struct FreedSpace {
    pub undo_steps: usize,
    pub freed_bytes: usize,
    pub files: ArtifactPackFiles,
}

/// 🙋️ What a person may answer; keeping everything is the answer of anyone who does not choose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FreeSpaceChoice {
    ExportFullCopy,
    FreeSpace,
    #[default]
    Cancel,
}

impl FreedSpace {
    /// 🗣️ The question in English and German, saying what is given up and what it gains.
    pub fn question(&self) -> (String, String) {
        let size = (self.freed_bytes as f64 / (1024.0 * 1024.0) * 10.0).round() / 10.0;
        let steps = self.undo_steps;
        (
            format!("Free up space? This gives up {steps} undo steps and frees {size} MiB. The document itself stays as it is. You can export a full copy first."),
            format!("Speicherplatz freigeben? Dabei gehen {steps} Rückgängig-Schritte verloren und {} MiB werden frei. Das Dokument selbst bleibt, wie es ist. Vorher lässt sich eine vollständige Kopie exportieren.", size.to_string().replace('.', ",")),
        )
    }
}

/// 📐️ Plans freeing the space of `envelope`, whose current document is `current`. `retire` takes the planned envelope back.
pub async fn freed_space<P, Mutation>(envelope: &ArtifactEnvelopeOwners<P, Mutation>, current: P, producer: &impl ArtifactGenesisProducer<P>, retire: impl FnOnce(ArtifactEnvelope<P, Mutation>)) -> Result<FreedSpace, VcsError>
where
    Mutation: OpText + OpBinary,
{
    let held = text_format::print_document_pack(envelope).await?;
    let mut start = document_materialize::create_document_envelope::<P, Mutation>(&envelope.schema, &envelope.id, current, envelope.backbone.clone(), producer);
    start.dialect = envelope.dialect.clone();
    start.owner = envelope.owner.clone();
    let files = text_format::print_document_pack(&start).await;
    retire(start);
    let files = files?;
    let freed_bytes = (held.pack.len() + held.spr.len()).saturating_sub(files.pack.len() + files.spr.len());
    Ok(FreedSpace { undo_steps: envelope.vcs.edits.len(), freed_bytes, files })
}
''')
sub(S+"🦀️.rs","pub use semio_os_store_text_io::text_format;\n",'pub use semio_os_store_text_io::text_format;\n#[path = "🧹️free-space/🦀️.rs"]\npub mod free_space;\n')

I=R+"/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️import-rebase/🦀️.rs"
s=open(I).read().rstrip("\n")
s+='''

/// 🧹️ Freeing space says what it gives up, defaults to keeping everything, and when the replacement is interrupted at any
/// turn the document is either the old one or the new one.
#[semio_framework_async_macros::async_test]
async fn freeing_space_interrupted_at_any_turn_leaves_the_old_or_the_new_document() {
    use semio_framework::kernel::DocumentArchiveLoadState;
    use semio_plugin::artifact_app_laws::{admit_document_archive_load, ensure_fixture_cancellation_issuer, fixture_renew_turn, OriginalFixtureCaller, LAW_DOCUMENT_LOAD_OPERATION};
    use semio_plugin::PluginApp;
    use semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer;
    use store::os_store::free_space::{freed_space, FreeSpaceChoice};
    assert_eq!(FreeSpaceChoice::default(), FreeSpaceChoice::Cancel);
    let mut finished = false;
    let mut interrupted_after = 0;
    while !finished {
        let mut app = context::app().await;
        for _ in 0..4 {
            context::dispatch(&mut app, RasterCommand::AddLayer(AddLayer { kind: "pixel".into() })).await;
        }
        let old = app.snapshot().expect("the document before");
        let plan = freed_space(app.0.stores.store.envelope(), app.snapshot().expect("the current document"), &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer, context::retire_raster_envelope).await.expect("a plan");
        assert_eq!(plan.undo_steps, 4);
        assert!(plan.freed_bytes > 0 && plan.question().0.contains("4 undo steps") && plan.question().1.contains("4 Rückgängig-Schritte"));
        let history = app.0.stores.store.envelope().vcs.edits.len();
        let archive = app.0.document_load_archive(&plan.files).expect("the replacement archive");
        let cx = app.1.cx();
        admit_document_archive_load(&mut app.0, LAW_DOCUMENT_LOAD_OPERATION, archive, cx).expect("the replacement is admitted");
        ensure_fixture_cancellation_issuer(&mut app.0, cx).expect("the cancellation issuer");
        let (grant, _) = cx.original_turn_ceiling();
        let mut state = DocumentArchiveLoadState::Running;
        for turn in 0..OriginalFixtureCaller::maximum_turns() {
            fixture_renew_turn(cx, OriginalFixtureCaller::turn_fuel(), grant).expect("renew the turn");
            if turn == interrupted_after {
                let _ = app.0.cancel_document_archive_load(LAW_DOCUMENT_LOAD_OPERATION);
            }
            let held = cx.retained_grant();
            app.0.maintenance_step(cx, held).expect("drive the replacement");
            state = app.0.ingest.document_archive_status(LAW_DOCUMENT_LOAD_OPERATION).expect("the replacement status").state;
            if !matches!(state, DocumentArchiveLoadState::Pending | DocumentArchiveLoadState::Running) {
                finished = state == DocumentArchiveLoadState::Ready && turn < interrupted_after;
                break;
            }
        }
        let read = app.snapshot().expect("the document after");
        assert!(read == old, "the document itself stays, interrupted after {interrupted_after} turns");
        let steps = app.0.stores.store.envelope().vcs.edits.len();
        assert!(steps == history || steps == 0, "the history is the old one or the new one, never part of it: {steps} of {history}, {state:?}");
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(old);
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(read);
        interrupted_after += 1 + interrupted_after / 16;
    }
}
'''
open(I,'w').write(s)
