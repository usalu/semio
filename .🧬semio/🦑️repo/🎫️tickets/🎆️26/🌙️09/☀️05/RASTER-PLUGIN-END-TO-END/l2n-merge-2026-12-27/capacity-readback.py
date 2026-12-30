import sys,re
R=sys.argv[1]
def sub(p,old,new,count=1):
    s=open(p).read(); assert s.count(old)==count,(p[-70:],old[:80],s.count(old)); open(p,'w').write(s.replace(old,new))
A=R+"/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/"
S=A+"🏅️standards/🔖️1/🪆️subsets/✳️any/"
F=R+"/🧰️framework/🔨️modules/"

# writer takes its bound from the reader's definition
C=A+"🔨️modules/🏠️host/🧰️owned/🧱️retirement-bounds/🦀️.rs"
s=open(C).read()
i=s.index("/// 🗃️ The bytes one document's records may own together.")
j=s.index("pub const RASTER_MAXIMUM_NESTED_BYTES"); j=s.index("\n",j)
s=s[:i]+'''/// 🗃️ The bytes one document's records may own together, taken from the archive every reader opens: an eighth of it, so the
/// records' encoded form, the images and the history fit beside them. A change past it is refused before it is saved.
pub const RASTER_MAXIMUM_NESTED_BYTES: usize = semio_os_kernel::channel::DOCUMENT_ARCHIVE_MAXIMUM_BYTES / 8;'''+s[j:]
open(C,'w').write(s)

# opening an exported document takes as many rows as the editor writes
sub(S+"✏️editor/🎞️reserved-import/📂️file/🦀️.rs","const JSON_ITEMS: usize = 512;","const JSON_ITEMS: usize = 4_096;")
N=S+"🧬️schema/📢️fault-notices/🦀️.rs"
s=open(N).read()
assert s.count("more than 512 changes")==1 and s.count("mehr als 512 Änderungen")==1
s=s.replace("more than 512 changes","more than 4,096 changes").replace("mehr als 512 Änderungen","mehr als 4.096 Änderungen")
rows=[("preflight-layer-vector-allocation-capacity","One stack holds too many layers. Put some of them into a group, then try again.","Ein Stapel enthält zu viele Ebenen. Einige in eine Gruppe legen und erneut versuchen."),
("preflight-byte-capacity","The document is as large as it can get and still be opened again. Delete or flatten layers, then try again.","Das Dokument ist so groß, wie es sein kann, um sich noch öffnen zu lassen. Ebenen löschen oder reduzieren und erneut versuchen."),
("preflight-item-capacity","The document holds too many records. Delete or flatten layers, then try again.","Das Dokument enthält zu viele Einträge. Ebenen löschen oder reduzieren und erneut versuchen."),
("preflight-map-item-capacity","The document holds as many images as it can. Delete or flatten layers, then try again.","Das Dokument enthält so viele Bilder, wie es fassen kann. Ebenen löschen oder reduzieren und erneut versuchen."),
("stroke-original-capacity","The stroke was not applied: the document holds as many images as it can. Delete or flatten layers, then paint again.","Der Strich wurde nicht übernommen: Das Dokument enthält so viele Bilder, wie es fassen kann. Ebenen löschen oder reduzieren und erneut malen."),
("preflight-string-allocation-capacity","A text in this document is too long to save. Shorten it, then try again.","Ein Text in diesem Dokument ist zum Speichern zu lang. Kürzen und erneut versuchen."),
("preflight-vector-allocation-capacity","A list in this document is too long to save. Shorten it, then try again.","Eine Liste in diesem Dokument ist zum Speichern zu lang. Kürzen und erneut versuchen."),
("candidate-observed-capacity","The change is too large to apply at once. Change less at a time.","Die Änderung ist zu groß, um sie auf einmal anzuwenden. Weniger auf einmal ändern.")]
k=s.index('            ("raster.import.json", ')
s=s[:k]+"".join(f'            ("raster.store.{c}", LocalizedLabel::native("{en}", "{de}")),\n' for c,en,de in rows)+s[k:]
open(N,'w').write(s)

# a rejected publication carries its refusal in the message
sub(F+"🎠️kernel/📜️history/🦀️.rs",'pub const CARRIER_FAULT_CODES: [&str; 3] = ["app.message", "value.refusal", "interactive-job.worker-continuation"];',
    'pub const CARRIER_FAULT_CODES: [&str; 4] = ["app.message", "value.refusal", "interactive-job.worker-continuation", "interactive-job.publication-rejected"];')
sub(F+"🛂️manifest/🔁️host-effects-choices-and-fault-notices/🟦️.ts",'export const CARRIER_FAULT_CODES: readonly string[] = ["app.message", "value.refusal", "interactive-job.worker-continuation"',
    'export const CARRIER_FAULT_CODES: readonly string[] = ["app.message", "value.refusal", "interactive-job.worker-continuation", "interactive-job.publication-rejected"')

# the save-and-reopen law
I=S+"✏️editor/🧪️tests/🔬️unit/🔁️import-rebase/🦀️.rs"
s=open(I).read().rstrip("\n")
s+='''

/// 🏷️ A layer of `kind` with a name of 255 characters.
fn reopen_layer(kind: &str, index: usize) -> RasterLayerNode {
    let mut layer = semio_s_artifact_raster_raster_model::create_layer_of_kind(kind).expect("a layer kind");
    match &mut layer {
        RasterLayerNode::Pixel { id, name, .. } | RasterLayerNode::Group { id, name, .. } | RasterLayerNode::Adjustment { id, name, .. } => {
            *id = format!("reopen-{kind}-{index}");
            *name = format!("{index:n>255}");
        }
    }
    layer
}

/// 📄️ The raster JSON of a document of `layers`, as its export writes it.
fn reopen_json(layers: Vec<RasterLayerNode>) -> Vec<u8> {
    let mut source = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    source.layers = layers;
    let json = semio_s_artifact_raster_raster_io_formats::export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(&source).expect("raster json export");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(source);
    json
}

/// 📥️ Sends `json` through the file import as the browser does.
async fn reopen_import(app: &mut context::RasterAppFixture, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, json: &[u8]) {
    let payload = format!("data:application/json;base64,{}", semio_framework_io_base64::base64_standard_encode(json));
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_raster_app().id }, command_id: "importPngFile".into() };
    for chunk in semio_framework::kernel::import_payload_chunks(&payload) {
        let args = semio_framework::kernel::import_chunk_arguments("example.json", &chunk, None);
        semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, Some(args), None, &meta, identity, app.1.cx(), raster_mounted_owner_policy().close).await.expect("staged JSON command dispatch");
    }
}

/// 💾️ Five hundred layers, forty of them adjustments, ten groups deep and with names of 255 characters, are saved, everything
/// is dropped, and the reopened document is the saved one.
#[semio_framework_async_macros::async_test]
async fn a_large_document_is_saved_and_reopens_as_itself() {
    use semio_plugin::PluginApp;
    let _turns = semio_plugin::artifact_app_laws::arm_host_worker_turns();
    let mut identity = rebase_identity();
    let mut nest = reopen_layer("pixel", 0);
    for depth in 1..=10 {
        let mut group = reopen_layer("group", depth);
        if let RasterLayerNode::Group { children, .. } = &mut group {
            children.push(nest);
        }
        nest = group;
    }
    let mut layers = vec![nest];
    layers.extend((0..40).map(|index| reopen_layer("brightnessContrast", index)));
    layers.extend((1..450).map(|index| reopen_layer("pixel", index)));
    let json = reopen_json(layers);
    let mut app = context::app().await;
    reopen_import(&mut app, &mut identity, &json).await;
    rebase_drive(&mut app, "local", &mut identity, 2_000_000).await;
    assert!(!app.has_pending_typed_operations(), "the import retires");
    let saved = app.snapshot().expect("the saved document");
    assert_eq!(saved.layers.len(), 490);
    let files = store::os_store::text_format::print_document_pack(app.0.stores.store.envelope()).await.expect("save");
    drop(app);
    let mut reopened = context::app().await;
    semio_plugin::artifact_app_laws::load_document(&mut reopened.0, &files, &mut identity, reopened.1.cx()).await.expect("reopen");
    let read = reopened.snapshot().expect("the reopened document");
    assert!(read == saved, "the reopened document is the saved one");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(saved);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(read);
}

/// 🚧️ A stack past its bound is refused before it enters the document: what is saved stays as it was.
#[semio_framework_async_macros::async_test]
async fn a_stack_past_its_bound_is_refused_and_the_saved_document_stays() {
    use semio_plugin::PluginApp;
    let _turns = semio_plugin::artifact_app_laws::arm_host_worker_turns();
    let mut identity = rebase_identity();
    let mut group = reopen_layer("group", 0);
    if let RasterLayerNode::Group { children, .. } = &mut group {
        children.extend((0..3000).map(|index| reopen_layer("pixel", index)));
    }
    let json = reopen_json(vec![group]);
    let mut app = context::app().await;
    let before = store::os_store::text_format::print_document_pack(app.0.stores.store.envelope()).await.expect("save");
    reopen_import(&mut app, &mut identity, &json).await;
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let refused = semio_plugin::artifact_app_laws::advance_registered_typed_operation_within(&mut app.0, meta.instance_id, raster_mounted_owner_policy(), &mut identity, app.1.cx(), 2_000_000).await;
    let _ = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, raster_mounted_owner_policy(), &mut identity, app.1.cx()).await;
    assert!(refused.map_or(true, |(receipt, _, _)| receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Fault)), "the refusal reaches the person");
    assert_eq!(rebase_layers(&app), 0);
    let after = store::os_store::text_format::print_document_pack(app.0.stores.store.envelope()).await.expect("save");
    assert_eq!((after.pack, after.spr), (before.pack, before.spr), "the saved state is untouched");
}
'''
open(I,'w').write(s)
