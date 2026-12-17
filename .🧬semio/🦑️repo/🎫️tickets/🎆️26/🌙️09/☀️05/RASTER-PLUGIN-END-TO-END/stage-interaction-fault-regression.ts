import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createTwoFilesPatch } from "diff";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/";
const paths = [root + "🔬️plugin-runtime-plugin-builder-contract-foundation/🎛️test-app-artifact-app/🦀️.rs", root + "🔬️plugin-runtime-plugin-builder-contract-part-5/🎚️selection-modes-verbs-and-hover/🦀️.rs"];
const hashes = ["c37d6233e7591e29909b2ecd8aeb71599308836ae6f1f49d9e28197128ec111a", "2ccb7bf14e6e5419d6b6ca86ddace4ab419755d00738c5a9693e95ce07eb2e99"];
const original = paths.map((path, index) => {
  const contents = readFileSync(path, "utf8");
  if (createHash("sha256").update(contents).digest("hex") !== hashes[index]) throw Error(`Source changed: ${path}`);
  return contents;
});
function replaceOnce(source: string, anchor: string, replacement: string): string {
  if (source.split(anchor).length !== 2) throw Error(`Anchor changed: ${anchor}`);
  return source.replace(anchor, replacement);
}
let foundation = replaceOnce(original[0]!, "    impl<const RETAINED: bool, const TOOLS: u8> ArtifactApp for TestApp<RETAINED, TOOLS> {", `thread_local! { static INTERACTION_TOPOLOGY_FAULT_ONCE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
impl<const RETAINED: bool, const TOOLS: u8> TestApp<RETAINED, TOOLS> {
    pub fn fail_next_interaction_topology() { INTERACTION_TOPOLOGY_FAULT_ONCE.with(|flag| flag.set(true)); }
}

    impl<const RETAINED: bool, const TOOLS: u8> ArtifactApp for TestApp<RETAINED, TOOLS> {`);
foundation = replaceOnce(foundation, "            let mut domains = BTreeMap::new();\n            let ordered = if doc.snapshot.label.is_empty()", `            if INTERACTION_TOPOLOGY_FAULT_ONCE.with(|flag| flag.replace(false)) { return Err(semio_framework_value::ValueError::invariant("injected interaction topology failure")); }
            let mut domains = BTreeMap::new();
            let ordered = if doc.snapshot.label.is_empty()`);
const test = `
    #[semio_framework_async_macros::async_test]
    async fn topology_failure_preserves_pruned_selection_for_retry() {
        let mut caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("caller admission");
        let mut context = caller.context();
        let cx = &mut context;
        let result = async {
            let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };
            let policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: grant, maintenance: grant, close: grant };
            let started = std::time::Instant::now();
            let mut progress = |value: semio_framework_value::native_encoding::NativeEncodeProgress| value.owned_bytes <= 1_048_576 && started.elapsed() < std::time::Duration::from_secs(60);
            let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("identity authority");
            let mut app = interaction_app_under_test(policy, &mut identity).await;
            app.dispatch_typed(TestCommand::SetLabel { value: "seed".into() }, &meta(), &mut identity, cx).await.expect("seed");
            reserved_action(&mut app, INTERACTION_SELECT_ACTION_ID, Some(&interaction_target_args(json!({ "domainId": "items", "merge": "replace", "method": "pick" }), "item-1")), &mut identity, cx).await;
            app.dispatch_typed(TestCommand::SetLabel { value: "".into() }, &meta(), &mut identity, cx).await.expect("delete");
            let expected = app.interaction.interaction_pruned_selection.clone().expect("delete retained a pruned selection");
            assert_eq!(expected.get("items").map(|selection| selection.ids.clone()), Some(vec!["item-1".to_string()]));
            app.interaction.interaction_topology_memo = None;
            TestApp::<false>::fail_next_interaction_topology();
            let failure = app.0.render_ctx().revalidate_interaction_on_document_change(&mut identity).await.expect_err("one-shot topology failure must reach the mounted caller");
            assert!(failure.message.contains("injected interaction topology failure"));
            assert_eq!(app.interaction.interaction_pruned_selection.as_ref(), Some(&expected), "failed revalidation must preserve pruned selection");
            app.0.render_ctx().revalidate_interaction_on_document_change(&mut identity).await.expect("retry succeeds");
            assert_eq!(app.interaction.interaction_pruned_selection.as_ref(), Some(&expected));
            app.dispatch_typed(TestCommand::SetLabel { value: "seed".into() }, &meta(), &mut identity, cx).await.expect("restore item at a fresh generation");
            assert_eq!(app.interaction_state().await.selection.get("items").map(|selection| selection.ids.clone()), Some(vec!["item-1".to_string()]));
            artifact_app_laws::close_registered_fixture_app(&mut app.0, app.1, cx).expect("close");
        }.await;
        let fuel = cx.fuel_remaining(); drop(context); caller.retire(fuel).expect("caller retirement"); result
    }
`;
const cases = replaceOnce(original[1]!, "    /// ↩️ A selection pruned because its id left the document", test + "\n    /// ↩️ A selection pruned because its id left the document");
const patch = [foundation, cases].map((code, index) => createTwoFilesPatch("a/" + paths[index], "b/" + paths[index], original[index]!, code)).join("");
writeFileSync(join(import.meta.dir, "interaction-topology-fault-regression.patch"), patch);
console.log("Created hash-bound mounted interaction fault patch");
