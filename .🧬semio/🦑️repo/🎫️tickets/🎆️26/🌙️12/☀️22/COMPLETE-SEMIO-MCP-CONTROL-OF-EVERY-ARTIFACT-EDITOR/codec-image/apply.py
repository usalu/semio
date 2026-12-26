#!/usr/bin/env python3
"""🧊️ The codec origin starts from the packed actor image instead of initialising the bare component again."""
import argparse
import pathlib
import sys

PLUGIN = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter"
EDITS = [
    (
        "🧊️prepared-instance/🦀️.rs",
        "pub fn instantiate(&self)->CoreInstance{",
        "after",
        " pub fn matches_module(&self,module:&Arc<CoreModule>)->bool{Arc::ptr_eq(&self.module,module)}\n",
        " /// 🧬️ A private instance in the sealed state: initialization is copied, never run again.\n"
        " pub fn instantiate(&self)->CoreInstance{\n"
        "  CoreInstance{module:Arc::clone(&self.module),memories:self.memories.clone(),tables:self.tables.clone(),globals:self.globals.clone(),data:self.data.clone(),elements:self.elements.clone(),machine:None,pool:FramePool::default(),next_host_call:1,preparation_storage:None}\n"
        " }\n",
    ),
    (
        "🔌️owned-semio-boundary/🌱️preparation/🦀️.rs",
        "pub fn instantiate_prepared(",
        "after",
        "            maximum_storage_bytes.min(OWNED_PREPARATION_STORAGE_BYTES), checkpoint)\n    }\n",
        "\n    /// 🧬️ Opens an instance already in the state this exact component's preparation sealed.\n"
        "    pub fn instantiate_prepared(&self, prepared: &PreparedCoreInstance) -> Result<OwnedSemioInstance, CoreError> {\n"
        "        if !prepared.matches_module(&self.actor_module) {\n"
        "            return Err(CoreError::Validation(\"prepared Core belongs to another compiled module\".into()));\n"
        "        }\n"
        "        Ok(OwnedSemioInstance { component_fingerprint: self.fingerprint(), core: prepared.instantiate() })\n"
        "    }\n",
    ),
    (
        "🏃️runtime/🔄️owned-runtime/🦀️.rs",
        "artifact.instantiate_prepared(",
        "replace",
        "        let actor = owned.artifact.instantiate().map_err(core_fault)?;\n",
        "        let actor = match owned.actor_preparation.as_deref() {\n"
        "            Some(prepared) => owned.artifact.instantiate_prepared(prepared),\n"
        "            None => owned.artifact.instantiate(),\n"
        "        }\n"
        "        .map_err(core_fault)?;\n",
    ),
    (
        "🏃️runtime/🧪️tests/🔬️owned-instance-open/🦀️.rs",
        "fn a_codec_origin_from_the_packed_image_",
        "before",
        "#[test]\nfn a_call_waiting_for_another_calls_assembly_",
        """#[semio_framework_async_macros::async_test]
async fn a_codec_origin_from_the_packed_image_answers_what_the_initialised_one_answers() {
    let mut original_observer=|_:semio_framework_value::native_encoding::NativeEncodeProgress|true;
    let mut original_recipient=semio_framework_value::native_encoding::NativeEncodeRetirementRecipient::new();
    let mut identity=crate::test_native_authority::original(&mut original_observer,&mut original_recipient);

    let bytes = std::fs::read(fixture_component()).expect("read plugin component");
    let runtime = OwnedRuntime::new(semio_framework_job::default_now_us);
    let bare = runtime.compile_component(&bytes).expect("compile plugin component");
    let mut packed = runtime.compile_component(&bytes).expect("compile plugin component");
    assert!(packed.prepare_actor(codec_budget().fuel, |_| true).expect("prepare the actor"), "the fixture component declares its preparation");

    let cancellation = GuestCallCancellation::default();
    let schema = FIXTURE_DOCUMENT_SCHEMA;
    let pair = runtime.codec_genesis(&bare, schema, MINTED_DOCUMENT_ID, codec_budget()).await.expect("genesis from the initialised origin");
    assert_eq!(runtime.codec_genesis(&packed, schema, MINTED_DOCUMENT_ID, codec_budget()).await.expect("genesis from the packed image"), pair);
    assert_eq!(
        runtime.codec_print_mirror(&packed, schema, &pair.pack, &pair.spr, codec_budget()).await.expect("print from the packed image"),
        runtime.codec_print_mirror(&bare, schema, &pair.pack, &pair.spr, codec_budget()).await.expect("print from the initialised origin"),
    );
    assert_eq!(
        runtime.codec_apply_ops(&packed, schema, &pair.pack, &pair.spr, &[], codec_budget(), &mut identity).await.expect("apply-ops from the packed image"),
        runtime.codec_apply_ops(&bare, schema, &pair.pack, &pair.spr, &[], codec_budget(), &mut identity).await.expect("apply-ops from the initialised origin"),
    );
    assert_eq!(
        runtime.codec_replay_envelopes_observed(&packed, schema, &pair.pack, &pair.spr, &[], codec_budget(), |_, _| {}, &cancellation).await.map_err(|fault| format!("{fault:?}")),
        runtime.codec_replay_envelopes_observed(&bare, schema, &pair.pack, &pair.spr, &[], codec_budget(), |_, _| {}, &cancellation).await.map_err(|fault| format!("{fault:?}")),
    );
    assert_eq!(runtime.describe(&packed, codec_budget()).await.expect("describe"), runtime.describe(&bare, codec_budget()).await.expect("describe"));
    let assembly = |compiled: &OwnedCompiledGuest| match &*compiled.codec_origin.lock() {
        OwnedCodecOriginState::Ready(origin) => origin.assembly_fuel,
        OwnedCodecOriginState::Absent | OwnedCodecOriginState::Assembling { .. } => panic!("the origin is ready after a codec call"),
    };
    assert!(assembly(&packed) < assembly(&bare), "the packed origin initialises nothing: {} against {} fuel", assembly(&packed), assembly(&bare));

    let (mut trapped, _) = runtime.codec_instance(&packed, codec_budget(), &mut |_, _| {}, None).expect("a clone of the origin");
    let (sibling, _) = runtime.codec_instance(&packed, codec_budget(), &mut |_, _| {}, None).expect("a second clone of the origin");
    let before = sibling.actor.as_ref().and_then(OwnedSemioInstance::memory).expect("memory").to_vec();
    trapped.actor.as_mut().and_then(OwnedSemioInstance::memory_mut).expect("memory").fill(0xff);
    let input = OwnedCodecInput { artifact_schema: schema, document_id: "", pack: &[], spr: &[], ops: &[] };
    begin_owned_operation(&mut trapped, OwnedOperation::PackSchemaHash, Some(serde_json::to_vec(&input).expect("encode codec input"))).ok();
    assert!(resume_owned_operation_observed(&mut trapped, OwnedOperation::PackSchemaHash, codec_budget().fuel, codec_budget().deadline_us, OwnedDeadline::Original, |_, _| {}, None).is_err(), "a clone with destroyed memory faults");
    assert_eq!(sibling.actor.as_ref().and_then(OwnedSemioInstance::memory).expect("memory"), before.as_slice(), "clones share no memory");
    assert_eq!(runtime.codec_genesis(&packed, schema, MINTED_DOCUMENT_ID, codec_budget()).await.expect("genesis after a clone faulted"), pair, "a faulted clone leaves the origin intact");
    crate::test_native_authority::close(&mut identity);
}

""",
    ),
]


def main():
    arguments = argparse.ArgumentParser()
    arguments.add_argument("--root", required=True, type=pathlib.Path)
    arguments.add_argument("--check", action="store_true")
    options = arguments.parse_args()
    planned = []
    for relative, marker, mode, anchor, text in EDITS:
        path = options.root / PLUGIN / relative
        source = path.read_text(encoding="utf-8")
        if marker in source:
            print(f"applied already: {relative}")
            continue
        if source.count(anchor) != 1:
            sys.exit(f"anchor found {source.count(anchor)} times: {relative}")
        replacement = {"after": anchor + text, "before": text + anchor, "replace": text}[mode]
        planned.append((path, source.replace(anchor, replacement), relative))
    for path, result, relative in planned:
        if not options.check:
            path.write_text(result, encoding="utf-8")
        print(f"{'would change' if options.check else 'changed'}: {relative}")


if __name__ == "__main__":
    main()
