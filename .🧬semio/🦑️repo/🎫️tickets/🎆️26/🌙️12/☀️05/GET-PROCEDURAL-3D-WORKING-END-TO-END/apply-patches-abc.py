import sys
P="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
def rep(path,old,new):
    s=open(P+path,encoding="utf-8").read()
    assert s.count(old)==1,(path,old[:60],s.count(old))
    open(P+path,"w",encoding="utf-8").write(s.replace(old,new))
H="🪝️mounts/👥️wp3-owners/🧪️test-hosts/🧵️retained-command/🦀️.rs"
rep(H,"    fn fixture_cancellation_lease<A: ArtifactApp>(",'''    /// 🔖️ Drives the front pending keyed command until it owns its lazily issued cancellation lease, so a law can read or cancel it.
    async fn issue_pending_lease<A: ArtifactApp + Default>(app: &mut VcsArtifactApp<A>, id: u64, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, cx: &mut semio_framework_job::StepContext<'_>) {
        for _ in 0..artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
            if app.tools.latest_wins_commands.get(id).expect("the admitted keyed command").lease.is_some() { return; }
            app.typed_ctx().advance_latest_wins_command_one(mounted_policy.preparation, cx).await.unwrap();
            if let Some((_, grant, progress, _)) = app.take_typed_operation_preparation_receipt() { assert_eq!(grant, mounted_policy.preparation); assert!(progress.fits(grant)); }
            plugin_job_yield_once().await;
        }
        panic!("the pending keyed command never owned its cancellation lease");
    }
    fn fixture_cancellation_lease<A: ArtifactApp>(''')
L="            let old_key = app.tools.latest_wins_commands.get(next_id).unwrap().lease.as_ref().unwrap().key.clone();"
rep(H,L,"            issue_pending_lease(&mut app, next_id, mounted_policy, cx).await;\n"+L)
L='        app.tools.latest_wins_commands.get_mut(operation_id).expect("the pending keyed command").lease.as_ref().expect("pending cancellation lease").cancel();'
rep(H,L,"        issue_pending_lease(&mut app, operation_id, mounted_policy, cx).await;\n"+L)
L='        let pending = *app.tools.latest_wins_order.items.front().expect("the admitted keyed command owns its exact pending slot");'
rep(H,L,L+"\n        issue_pending_lease(&mut app, pending, mounted_policy, cx).await;")
B="🧪️testing/🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs"
rep(B,"        let grant = fixture_close_grant(mounted_policy);\n        let work_before = cx.original_work_units_spent();","        let baseline = fixture_close_grant(mounted_policy);\n        let mut grant = baseline;\n        let work_before = cx.original_work_units_spent();")
rep(B,"            let demand = app.close_retirement_demands(grant.maximum_copy_bytes)?;\n            let available = semio_plugin_ownership::bounded_ownership::original_lifecycle_grant(cx, grant);","            let demand = app.close_retirement_demands(baseline.maximum_copy_bytes)?;\n            grant = semio_plugin_mounted_owner::covering_close_grant(baseline, baseline, demand, cx.retained_grant());\n            let available = semio_plugin_ownership::bounded_ownership::original_lifecycle_grant(cx, grant);")
C="🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🔚️close-turn-wire-input-and-no-state-disposers/🦀️.rs"
rep(C,"            if !std::sync::Arc::ptr_eq(&original_transient_root, &transient.current_root()) {\n                break;\n            }","            if transient.close_terminal_is_empty() {\n                break;\n            }")
rep(C,"        assert!(!std::sync::Arc::ptr_eq(&original_transient_root, &transient.current_root()));\n        drop(original_transient_root);",'        assert!(transient.close_terminal_is_empty(), "closing moves the root into custody and leaves no substitute");\n        drop(original_transient_root);')
print("ok")
