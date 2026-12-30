import sys
R=sys.argv[1]
def sub(p,old,new,count=1):
    s=open(p).read(); assert s.count(old)==count,(p[-70:],old[:80],s.count(old)); open(p,'w').write(s.replace(old,new))
A=R+"/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/"
E=A+"🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/"

C=A+"🔨️modules/🏠️host/🧰️owned/📐️bounds-census/🦀️.rs"
sub(C,"        if source_bytes > RASTER_OWNED_FIELD_BYTES || candidate_bytes > RASTER_OWNED_FIELD_BYTES {\n            return Err(\"raster-store.preflight-layer-vector-allocation-capacity\");",
      "        if source_bytes > RASTER_LAYER_STACK_BYTES || candidate_bytes > RASTER_LAYER_STACK_BYTES {\n            return Err(\"raster-store.preflight-layer-vector-allocation-capacity\");")
s=open(C).read()
i=s.index("pub struct ")
i=s.rfind("\n\n",0,i)+2
s=s[:i]+"/// 🗂️ The largest allocation one stack of layers may hold. A stack is many layers, not one owned field, so the field page\n/// does not bound it.\npub const RASTER_LAYER_STACK_BYTES: usize = 1 << 20;\n\n"+s[i:]
open(C,'w').write(s)

I=E+"🔁️import-rebase/🦀️.rs"
s=open(I).read()
old='plugin_id: "framework".into(), app_id: meta.instance_id.to_string() }, command_id: "undo".into()'
assert s.count(old)==3,s.count(old)
s=s.replace(old,'plugin_id: "framework".into(), app_id: create_raster_app().id }, command_id: "undo".into()')
s=s.rstrip("\n")+'''

/// 🗂️ A document holds many layers: the stack is bounded by its own allocation, not by the page of one field.
#[semio_framework_async_macros::async_test]
async fn forty_layers_are_added_one_by_one() {
    use semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer;
    let mut app = context::app().await;
    let before = rebase_layers(&app);
    for _ in 0..40 {
        context::dispatch(&mut app, RasterCommand::AddLayer(AddLayer { kind: "pixel".into() })).await;
    }
    assert_eq!(rebase_layers(&app), before + 40);
}
'''
open(I,'w').write(s)

S=E+"📥️archive-selection/🦀️.rs"
sub(S,"            fixture_renew_turn(cx, OriginalFixtureCaller::turn_fuel(), fresh_grant).expect(\"renew the selection turn\");\n",
      "            fixture_renew_turn(cx, OriginalFixtureCaller::turn_fuel(), fresh_grant).expect(\"renew the selection turn\");\n            let unspent = cx.fuel_remaining();\n")
sub(S,'.expect("lend the caller\'s Work for selection");\n','.expect("lend the turn\'s Work for selection");\n            assert!(cx.fuel_remaining() < unspent, "selection identity encoding is charged to the turn");\n')
sub(S,'    assert!(work_progress > 0, "selection identity encoding reports physical work");\n','    assert_eq!(work_progress, 0, "selection borrows the turn\'s Work, never the handed identity, which holds no Work loan in a guest");\n')

P=R+"/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs"
sub(P,"async fn poll_document_archive_load(&mut self, operation: u64, _identity: &mut EntityIdentityAuthority<'_>,","async fn poll_document_archive_load(&mut self, operation: u64, identity: &mut EntityIdentityAuthority<'_>,")
sub(P,"""            let initialized = semio_plugin_retained_command_operation::typed_operation::with_turn_identity(cx, async |identity| self.render_ctx().initialize_document_interaction(identity, true).await).await;
            if let Err(fault) = initialized.map_err(|error| error.into_fault()).and_then(|opened| opened) {""","""            let initialized = match self.render_ctx().initialize_document_interaction(identity, false).await {
                Ok(false) if cx.should_yield() || cx.fuel_remaining() == 0 => return Ok(protocol::DocumentArchiveLoadStatus { state: protocol::DocumentArchiveLoadState::Running, ..seen }),
                Ok(false) => semio_plugin_retained_command_operation::typed_operation::with_turn_identity(cx, async |identity| self.render_ctx().initialize_document_interaction(identity, true).await).await.map_err(|error| error.into_fault()).and_then(|opened| opened),
                opened => opened,
            };
            if let Err(fault) = initialized {""")
