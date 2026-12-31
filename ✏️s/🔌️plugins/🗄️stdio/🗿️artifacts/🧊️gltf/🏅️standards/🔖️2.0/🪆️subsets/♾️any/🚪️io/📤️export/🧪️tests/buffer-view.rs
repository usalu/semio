//! 🧪️ Paid retained buffer-view extension ownership and cancellation laws.
use super::{GltfJson, ViewExtensionsBuilder};
use semio_framework_pack_json::{retained_alias, ArtifactCanonicalJsonTree, ArtifactCanonicalJsonTreeCursor};
use semio_framework_value::{NativeDecodeControl, RetainedCloneGrant, RetainedWorkPoll, retirement::RetireOwned, retained_clone::RetainedCloneSource};
#[path = "../../../../../../../../../../../../🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🧪️tests/🧰️support/🔐️authorities/🦀️.rs"]
mod authorities;
use authorities::{Authorities, WORK};

fn grant(copy: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: copy, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 256 }
}
fn owned<T: RetireOwned + Sync>(value: T, payer: &mut Authorities, control: &mut NativeDecodeControl<'_>) -> RetainedCloneSource<T> {
    let mut admission = RetainedCloneSource::<T>::admission_owned(value, ());
    let mut output = None;
    for _ in 0..64 {
        let turn = payer.effect(control, grant(1 << 20), WORK, |_, effect| match admission.phase() {
            "ready" => admission.take_output(&mut output, effect),
            "projectionStart" => admission.project_owned(effect),
            _ => admission.advance(effect),
        });
        turn.result.unwrap();
        if admission.terminal_is_empty() { break; }
    }
    assert!(admission.terminal_is_empty());
    output.expect("retained source")
}
fn retire<T: RetireOwned + Sync>(source: &mut RetainedCloneSource<T>, payer: &mut Authorities, control: &mut NativeDecodeControl<'_>) {
    let denied = payer.effect(control, grant(0), WORK, |_, effect| source.close_step(0, effect));
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("denied retirement pending") };
    assert_eq!(denied.result.unwrap().progress(), Default::default());
    for _ in 0..100_000 {
        if source.terminal_is_empty() { break; }
        let turn = payer.effect(control, grant(1 << 20), WORK, |_, effect| source.close_step(effect.grant().maximum_copy_bytes, effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("retirement pending") };
        turn.result.unwrap();
    }
    assert!(source.terminal_is_empty());
}
fn tagged(value: &serde_json::Value) -> GltfJson {
    let tag = value[0].as_str().unwrap();
    match tag {
        "null" => GltfJson::Null,
        "bool" | "boolean" => GltfJson::Bool(value[1].as_bool().unwrap()),
        "number" => GltfJson::Number(value[1].as_f64().unwrap()),
        "string" => GltfJson::String(value[1].as_str().unwrap().to_owned()),
        "array" => GltfJson::Array(value[1].as_array().unwrap().iter().map(tagged).collect()),
        "object" => GltfJson::Object(value[1].as_array().unwrap().iter().map(|pair| (pair[0].as_str().unwrap().to_owned(), tagged(&pair[1]))).collect()),
        _ => panic!("unknown neutral tag"),
    }
}
fn member(value: &GltfJson, key: &str) -> GltfJson {
    let GltfJson::Object(fields) = value else { panic!("expected tagged object") };
    fields.iter().find(|(name, _)| name == key).unwrap().1.clone()
}

#[test]
fn paid_extension_builder_replays_ordered_oracle_and_retires_each_frontier() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("buffer-view-remapping-fixture.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap().iter().filter(|case| ["primary-two", "duplicate-extensions", "nonobject-selector", "missing-selector", "nonnumeric-first-selector"].contains(&case["name"].as_str().unwrap())) {
        let original = member(&tagged(&case["views"][0]), "extensions");
        let expected = case.get("expected").map(|values| member(&tagged(&values[0]), "extensions"));
        let should_refuse = case.get("error").is_some();
        let primary = case["primary"].as_u64().unwrap() as usize;
        for stop in [0, 1, 3, 10, usize::MAX] {
            let mut payer = Authorities::new();
            let mut observe = |_| true;
            let mut control = NativeDecodeControl::new(1 << 24, &mut observe);
            let mut source = owned(original.clone(), &mut payer, &mut control);
            let mut foreign = owned(original.clone(), &mut payer, &mut control);
            let denied = payer.effect(&mut control, grant(0), WORK, |_, effect| ViewExtensionsBuilder::admit(source.borrow(), primary, effect)).unwrap();
            assert!(denied.is_none());
            let (mut builder, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| ViewExtensionsBuilder::admit(source.borrow(), primary, effect)).unwrap().unwrap();
            if let Some(index) = builder.next_ordinal().unwrap() {
                assert!(payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| builder.advance(foreign.borrow(), index, effect)).is_err());
                assert!(payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| builder.advance(source.borrow(), index + 1, effect)).is_err());
                let denied = payer.effect(&mut control, grant(0), WORK, |_, effect| builder.advance(source.borrow(), index, effect)).unwrap();
                assert_eq!(denied, Default::default());
            }
            let mut refused = false;
            for step in 0..100_000 {
                if step == stop || builder.is_complete().unwrap() { break; }
                let index = builder.next_ordinal().unwrap().unwrap();
                let result = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| builder.advance(source.borrow(), index, effect));
                match result { Ok(progress) => assert!(progress.fits(grant(1 << 20))), Err(_) => { refused = true; break; } }
            }
            if stop == usize::MAX {
                assert_eq!(refused, should_refuse);
                if !refused {
                    assert!(builder.is_complete().unwrap());
                    let mut output = None;
                    assert!(payer.effect(&mut control, grant(0), WORK, |_, effect| builder.take(source.borrow(), &mut output, effect)).unwrap().is_none());
                    assert!(output.is_none());
                    payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| builder.take(source.borrow(), &mut output, effect)).unwrap().unwrap();
                    assert!(builder.terminal_is_empty());
                    let mut wrapper = owned(output.unwrap(), &mut payer, &mut control);
                    let reference = wrapper.borrow().project(0, |value| value as &dyn ArtifactCanonicalJsonTree);
                    let (alias, _) = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| retained_alias(reference, effect)).unwrap().unwrap();
                    let (mut cursor, _) = ArtifactCanonicalJsonTreeCursor::admit(alias, grant(1 << 20)).unwrap_or_else(|(error, _)| panic!("cursor admission: {error}"));
                    let mut bytes = Vec::new();
                    let mut page = [0; 1];
                    for _ in 0..100_000 {
                        if cursor.terminal_is_empty() { break; }
                        let step = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| cursor.advance(&mut page, effect)).unwrap();
                        bytes.extend_from_slice(&page[..step.written_bytes]);
                    }
                    assert!(cursor.is_complete());
                    assert_eq!(serde_json::from_slice::<GltfJson>(&bytes).unwrap(), expected.unwrap());
                    retire(&mut wrapper, &mut payer, &mut control);
                }
            }
            let mut cancelled = owned(builder, &mut payer, &mut control);
            retire(&mut cancelled, &mut payer, &mut control);
            retire(&mut foreign, &mut payer, &mut control);
            retire(&mut source, &mut payer, &mut control);
        }
    }
}
