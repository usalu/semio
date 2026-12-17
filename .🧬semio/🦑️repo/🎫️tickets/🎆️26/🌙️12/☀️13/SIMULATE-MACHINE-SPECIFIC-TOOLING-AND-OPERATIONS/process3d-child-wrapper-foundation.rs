//! 🪆️ Process-owned exact child dialects and borrowed composition projection.
use semio_framework_schema_composition::{ChildFieldRefs, ChildRefVisitor};
use semio_framework_value::retirement::RetireOwned;
use std::ops::Deref;
use semio_framework_value::ToValue;
use semio_framework_pack_json::ArtifactCanonicalJsonTree;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use store::os_store::artifact_child::ArtifactChild;

fn child_value_matches(value: &semio_framework_value::DslValue, subset: &str) -> bool {
    use semio_framework_value::DslValue;
    fn object(value: &DslValue, length: usize) -> Option<&[(String, DslValue)]> {
        match value { DslValue::Object(fields) if fields.len() == length => Some(fields), _ => None }
    }
    fn field<'a>(fields: &'a [(String, DslValue)], name: &str) -> Option<&'a DslValue> {
        fields.iter().find(|(key, _)| key == name).map(|(_, value)| value)
    }
    let Some(root) = object(value, 2) else { return false };
    let Some(target) = field(root, "target").and_then(|v| object(v, 2)) else { return false };
    let Some(dialect) = field(target, "dialect").and_then(|v| object(v, 3)) else { return false };
    matches!((field(dialect, "artifactKind"), field(dialect, "standard"), field(dialect, "subset")),
        (Some(DslValue::String(kind)), Some(DslValue::String(standard)), Some(DslValue::String(found))) if kind == "s.stdio.semio" && standard == "v1" && found == subset)
}

fn child_record_matches(value: &semio_framework_dsl_record::FieldValue, subset: &str) -> bool {
    match value { semio_framework_dsl_record::FieldValue::Record(record) => child_record_header_matches(record, subset), _ => false }
}
fn child_record_header_matches(record: &semio_framework_dsl_record::RecordValue, subset: &str) -> bool {
    use semio_framework_dsl_record::FieldValue;
    if record.fields.len() != 2 { return false; }
    let Some(FieldValue::Record(target)) = record.get(1) else { return false };
    if target.fields.len() != 4 { return false; }
    matches!((target.get(1), target.get(2), target.get(3)),
        (Some(FieldValue::Text(kind)), Some(FieldValue::Text(standard)), Some(FieldValue::Text(found))) if kind == "s.stdio.semio" && standard == "v1" && found == subset)
}

macro_rules! child {
    ($name:ident, $snapshot:ty, $subset:literal) => {
        #[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone)]
        pub struct $name(ArtifactChild<$snapshot>);
        impl $name {
            /// 🏗️ Creates an exact child identity for this slot's declared dialect.
            pub fn new(child_id: String, artifact_id: String) -> Self {
                Self(ArtifactChild::new(child_id, semio_framework_artifact_reference::ArtifactRef { artifact_id, dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: $subset.into() } }))
            }
            /// 🛂️ Preserves the original child unchanged if its exact dialect differs.
            pub fn try_wrap(child: ArtifactChild<$snapshot>) -> Result<Self, ArtifactChild<$snapshot>> {
                let dialect = &child.target.dialect;
                if dialect.artifact_kind == "s.stdio.semio" && dialect.standard == "v1" && dialect.subset == $subset {
                    Ok(Self(child))
                } else {
                    Err(child)
                }
            }
            /// 🪆️ Attaches a local materialization without changing the persisted dialect.
            pub fn with_local_owner<T: std::any::Any + Send + Sync>(mut self, owner: std::sync::Arc<T>) -> Self {
                self.0.set_local_owner(owner);
                self
            }
            /// 🪆️ Replaces the local materialization without changing the persisted dialect.
            pub fn set_local_owner<T: std::any::Any + Send + Sync>(&mut self, owner: std::sync::Arc<T>) { self.0.set_local_owner(owner); }
            /// 📤️ Transfers a matching materialization and preserves a mismatched one.
            pub fn take_local_owner<T: std::any::Any + Send + Sync>(&mut self) -> Result<Option<std::sync::Arc<T>>, &'static str> { self.0.take_local_owner() }
            /// 🧵️ Attaches local text without changing the persisted dialect.
            pub fn with_local_text(mut self, text: std::sync::Arc<str>) -> Self { self.0.set_local_text(text); self }
            /// 🧵️ Replaces local text without changing the persisted dialect.
            pub fn set_local_text(&mut self, text: std::sync::Arc<str>) { self.0.set_local_text(text); }
            /// 📤️ Returns the owned child; recreating a wrapper requires validation.
            pub fn into_child(self) -> ArtifactChild<$snapshot> { self.0 }
        }
        impl Deref for $name {
            type Target = ArtifactChild<$snapshot>;
            fn deref(&self) -> &Self::Target { &self.0 }
        }
        impl semio_framework_value::ToValue for $name {
            fn to_value(&self) -> semio_framework_value::DslValue { self.0.to_value() }
            fn to_value_controlled(&self, control: &mut semio_framework_value::native_encoding::NativeEncodeControl<'_>) -> Result<semio_framework_value::DslValue, semio_framework_value::ValueError> {
                self.0.to_value_controlled(control)
            }
        }
        impl semio_framework_pack_json::ArtifactCanonicalJsonTree for $name {
            fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, semio_framework_value::ValueError> { self.0.canonical_tree_node() }
            fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree, semio_framework_value::ValueError> { self.0.canonical_tree_child(ordinal) }
            fn canonical_tree_key(&self, ordinal: usize) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>, semio_framework_value::ValueError> { self.0.canonical_tree_key(ordinal) }
        }
        impl semio_framework_dsl_record::BorrowedDslRecord for $name {
            const RECORD: semio_framework_dsl_record::BorrowedRecordSpec = <ArtifactChild<$snapshot> as semio_framework_dsl_record::BorrowedDslRecord>::RECORD;
        }
        impl semio_framework_dsl_record::BorrowedDslField for $name {
            const SHAPE: semio_framework_dsl_record::BorrowedShape = semio_framework_dsl_record::BorrowedShape::Record(semio_framework_dsl_record::borrowed_record::<Self>);
        }
        impl semio_framework_value_native_owned_try_map::NativeReceiveTryMap<ArtifactChild<$snapshot>> for $name {
            fn try_from_native(value: &ArtifactChild<$snapshot>, control: &mut semio_framework_value::native_decoding::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> {
                control.checkpoint()?;
                let dialect = &value.target.dialect;
                if value.local_owner.is_some() || dialect.artifact_kind != "s.stdio.semio" || dialect.standard != "v1" || dialect.subset != $subset {
                    return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "process child slot dialect mismatch"));
                }
                control.scoped_stage(|control| {
                    control.begin_stage(5)?;
                    let child_id = control.copy_text(&value.child_id)?; control.step()?;
                    let artifact_id = control.copy_text(&value.target.artifact_id)?; control.step()?;
                    let artifact_kind = control.copy_text(&dialect.artifact_kind)?; control.step()?;
                    let standard = control.copy_text(&dialect.standard)?; control.step()?;
                    let subset = control.copy_text(&dialect.subset)?; control.step()?;
                    Ok(Self(ArtifactChild::new(child_id, semio_framework_artifact_reference::ArtifactRef {
                        artifact_id,
                        dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind, standard, subset },
                    })))
                })
            }
        }
        unsafe impl semio_framework_value_native_owned::native_decoding::owned::NativeRecordFields for $name {
            fn native_schema_count() -> usize { <ArtifactChild<$snapshot> as semio_framework_value_native_owned::native_decoding::owned::NativeRecordFields>::native_schema_count() }
            fn native_schema_field(index: usize) -> Option<semio_framework_value_native_owned::native_decoding::owned::NativeRecordSchema> { <ArtifactChild<$snapshot> as semio_framework_value_native_owned::native_decoding::owned::NativeRecordFields>::native_schema_field(index) }
        }
        impl<I: semio_framework_value_native_owned::native_decoding::owned::tree::NativeValueSource + ?Sized> semio_framework_value_native_owned::native_decoding::NativeReceive<I> for $name {
            type Receiver = semio_framework_value_native_owned_try_map::NativeTryMappedReceiver<I, ArtifactChild<$snapshot>, Self>;
            fn receiver() -> Self::Receiver { Self::Receiver::new() }
        }
        impl semio_framework_dsl_record::DslField for $name {
            fn projection_view(&self, path: &[usize]) -> Result<semio_framework_dsl_record::native_encoding::FieldProjectionView<'_>, semio_framework_value::ValueError> { semio_framework_dsl_record::DslField::projection_view(&self.0, path) }
            fn projection_key(&self, path: &[usize], index: usize) -> Result<&str, semio_framework_value::ValueError> { semio_framework_dsl_record::DslField::projection_key(&self.0, path, index) }
            fn shape() -> semio_framework_dsl_record::Shape { <ArtifactChild<$snapshot> as semio_framework_dsl_record::DslField>::shape() }
            fn shape_controlled<C: semio_framework_dsl_record::NativeSchemaControl>(control: &mut C) -> Result<semio_framework_dsl_record::Shape, semio_framework_value::ValueError> { <ArtifactChild<$snapshot> as semio_framework_dsl_record::DslField>::shape_controlled(control) }
            fn to_value(&self) -> semio_framework_dsl_record::FieldValue { semio_framework_dsl_record::DslField::to_value(&self.0) }
            fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<semio_framework_dsl_record::FieldValue, semio_framework_value::ValueError> { semio_framework_dsl_record::DslField::to_value_controlled(&self.0, control) }
            fn to_record_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<semio_framework_dsl_record::RecordValue, semio_framework_value::ValueError> { semio_framework_dsl_record::DslField::to_record_controlled(&self.0, control) }
            fn from_value(value: &semio_framework_dsl_record::FieldValue) -> Result<Self, String> {
                if !child_record_matches(value, $subset) { return Err("process child slot dialect mismatch".into()); }
                <ArtifactChild<$snapshot> as semio_framework_dsl_record::DslField>::from_value(value).map(Self)
            }
            fn from_value_controlled(value: &semio_framework_dsl_record::FieldValue, control: &mut semio_framework_value::native_decoding::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> {
                control.checkpoint()?;
                if !child_record_matches(value, $subset) { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "process child slot dialect mismatch")); }
                <ArtifactChild<$snapshot> as semio_framework_dsl_record::DslField>::from_value_controlled(value, control).map(Self)
            }
            fn from_record_controlled(record: &semio_framework_dsl_record::RecordValue, control: &mut semio_framework_value::native_decoding::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> {
                control.checkpoint()?;
                if !child_record_header_matches(record, $subset) { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "process child slot dialect mismatch")); }
                <ArtifactChild<$snapshot> as semio_framework_dsl_record::DslField>::from_record_controlled(record, control).map(Self)
            }
        }
        impl semio_framework_dsl_record::receiving::owned::scalar_sealed::Sealed for $name {}
        impl semio_framework_dsl_record::receiving::owned::OwnedScalar for $name {
            fn creation_bytes() -> usize { <ArtifactChild<$snapshot> as semio_framework_dsl_record::receiving::owned::OwnedScalar>::creation_bytes() }
            fn take_source(source: &mut Option<semio_framework_dsl_record::FieldValue>) -> Result<Self, semio_framework_value::ValueError> {
                if !source.as_ref().is_some_and(|value| child_record_matches(value, $subset)) { return Err(semio_framework_dsl_record::receiving::owned::invalid()); }
                <ArtifactChild<$snapshot> as semio_framework_dsl_record::receiving::owned::OwnedScalar>::take_source(source).map(Self)
            }
        }
        impl semio_framework_dsl_record::receiving::owned::DslOwnedReceivingField for $name {
            type Cursor = semio_framework_dsl_record::receiving::owned::ScalarReceiving<Self>;
            fn receiving_cursor() -> Self::Cursor { Self::Cursor::default() }
        }
        impl semio_framework_value::FromValue for $name {
            fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
                if !child_value_matches(&value, $subset) { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "process child slot dialect mismatch")); }
                <ArtifactChild<$snapshot> as semio_framework_value::FromValue>::from_value(value).map(Self)
            }
            fn from_value_controlled(value: &semio_framework_value::DslValue, control: &mut semio_framework_value::native_decoding::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> {
                control.checkpoint()?;
                if !child_value_matches(value, $subset) { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "process child slot dialect mismatch")); }
                <ArtifactChild<$snapshot> as semio_framework_value::FromValue>::from_value_controlled(value, control).map(Self)
            }
        }
        impl semio_framework_dsl_record::DslReceivingField for $name {
            fn receive_value(value: &semio_framework_dsl_record::FieldValue, output: &mut Option<Self>, owner: &mut semio_framework_dsl_record::receiving::NativeSnapshotDecodeOwner<'_, '_>) -> semio_framework_dsl_record::receiving::ReceivingOutcome {
                use semio_framework_dsl_record::receiving::{NativeSnapshotFailure, owned::invalid, receiving_turn};
                use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
                receiving_turn(|meter| {
                    meter.take(owner.receive_nested::<ArtifactChild<$snapshot>, Self, NativeSnapshotFailure>(output, &mut |frame, result, marker, failure, original| receiving_turn(|meter| {
                        meter.take(<ArtifactChild<$snapshot> as semio_framework_dsl_record::DslReceivingField>::receive_value(value, frame, original))?;
                        let bytes = std::mem::size_of::<Self>();
                        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: bytes, maximum_depth: 1, ..Default::default() };
                        meter.take(original.effect(grant, marker, failure, &mut |performed, physical| {
                            let child = frame.as_ref().ok_or_else(invalid)?;
                            let dialect = &child.target.dialect;
                            if dialect.artifact_kind != "s.stdio.semio" || dialect.standard != "v1" || dialect.subset != $subset { return Err(invalid()); }
                            *result = Some(Self(frame.take().ok_or_else(invalid)?));
                            *performed = true;
                            *physical = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
                            Ok(())
                        }))?;
                        Ok(())
                    })))?;
                    Ok(())
                })
            }
        }
        impl ChildFieldRefs for $name {
            const MANY: bool = false;
            fn visit_child_field<'a, V: ChildRefVisitor<'a>>(&'a self, slot: &'static str, visitor: &mut V) -> Result<(), V::Error> {
                self.0.visit_child_field(slot, visitor)
            }
        }
        impl RetireOwned for $name {
            type RetirementCursor = <ArtifactChild<$snapshot> as RetireOwned>::RetirementCursor;
            fn retirement_seed(self) -> Self::RetirementCursor { self.0.retirement_seed() }
            fn controlled_retirement_supported() -> bool { <ArtifactChild<$snapshot> as RetireOwned>::controlled_retirement_supported() }
        }
    };
}
child!(ProcessBrepChild, SemioBrepSnapshot, "brep");
child!(ProcessFlowChild, SemioFlowSnapshot, "flow");

#[cfg(test)]
#[path = "../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/🧪️testing/📥️admission/receiver-driver.rs"]
mod receiver_driver;

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_artifact_reference::{ArtifactDialect, ArtifactRef};
    use semio_framework_schema_composition::ChildRefFields;

    fn child<S>(kind: &str, standard: &str, subset: &str) -> ArtifactChild<S> {
        ArtifactChild::new("child".into(), ArtifactRef { artifact_id: "target".into(), dialect: ArtifactDialect { artifact_kind: kind.into(), standard: standard.into(), subset: subset.into() } })
    }

    #[derive(Default)]
    struct Seen { steps: usize, slot: &'static str, subset: String }
    impl<'a> ChildRefVisitor<'a> for Seen {
        type Error = ();
        fn step(&mut self) -> Result<(), ()> { self.steps += 1; Ok(()) }
        fn child(&mut self, slot: &'static str, fields: ChildRefFields<'a>) -> Result<(), ()> {
            self.slot = slot;
            self.subset = fields.subset.to_owned();
            Ok(())
        }
    }

    #[test]
    fn native_checked_receiver_refuses_wrong_slots_and_retires_its_custody() {
        use semio_framework_value_native_owned::native_decoding::NativeReceiver;
        let mut bank = super::receiver_driver::bank();
        for subset in ["brep", "flow"] {
            let raw = child::<SemioBrepSnapshot>("s.stdio.semio", "v1", subset);
            let source = super::receiver_driver::admit(&mut bank, raw.to_value());
            let mut receiver = <ProcessBrepChild as semio_framework_value_native_owned::native_decoding::NativeReceive<semio_framework_value::DslValue>>::receiver();
            let result = super::receiver_driver::receive_cut(&mut receiver, source.borrow(), &mut bank, 4096, None);
            if subset == "brep" {
                let output = result.unwrap().expect("valid child is published");
                assert_eq!(output.target.dialect.subset, "brep");
                super::receiver_driver::retire(output, &mut bank);
            } else {
                assert!(result.is_err());
                assert!(!receiver.output_ready());
            }
            super::receiver_driver::close(&mut receiver, &mut bank, 4096);
            assert!(receiver.terminal_is_empty());
            drop(receiver);
            super::receiver_driver::close_source(source, &mut bank);
        }
    }

    #[test]
    fn wrong_dialect_dsl_value_is_refused_before_owned_source_moves() {
        use semio_framework_dsl_record::{DslField, receiving::owned::OwnedScalar};
        let wrong = child::<SemioBrepSnapshot>("s.stdio.semio", "v1", "flow");
        let value = DslField::to_value(&wrong);
        assert!(<ProcessBrepChild as DslField>::from_value(&value).is_err());
        let mut source = Some(value.clone());
        assert!(<ProcessBrepChild as OwnedScalar>::take_source(&mut source).is_err());
        assert_eq!(source, Some(value));
    }

    #[test]
    fn wrong_slot_returns_original_child_and_local_owner() {
        let owner=std::sync::Arc::new(73_u32);
        let raw=child::<SemioBrepSnapshot>("s.stdio.semio","v1","flow").with_local_owner(owner.clone());
        let rejected=ProcessBrepChild::try_wrap(raw).unwrap_err();
        assert_eq!(rejected.child_id,"child");
        assert_eq!(rejected.target.artifact_id,"target");
        assert_eq!(rejected.target.dialect.subset,"flow");
        let retained=rejected.local_owner::<u32>().expect("rejected child retains local owner");
        assert!(std::sync::Arc::ptr_eq(&retained,&owner));
    }

    #[test]
    fn typed_children_refuse_wrong_slots_and_project_the_valid_reference() {
        let wrong = child::<SemioBrepSnapshot>("s.stdio.semio", "v1", "flow");
        let original = wrong.clone();
        assert_eq!(ProcessBrepChild::try_wrap(wrong).unwrap_err(), original);
        assert!(ProcessFlowChild::try_wrap(child::<SemioFlowSnapshot>("s.stdio.semio", "v1", "brep")).is_err());
        assert!(ProcessBrepChild::try_wrap(child::<SemioBrepSnapshot>("s.stdio.semio", "v2", "brep")).is_err());
        assert!(ProcessBrepChild::try_wrap(child::<SemioBrepSnapshot>("other", "v1", "brep")).is_err());
        let valid = ProcessBrepChild::try_wrap(child::<SemioBrepSnapshot>("s.stdio.semio", "v1", "brep")).unwrap();
        let mut valid = valid.with_local_owner(std::sync::Arc::new(17_u32));
        assert!(valid.take_local_owner::<String>().is_err());
        assert_eq!(*valid.take_local_owner::<u32>().unwrap().unwrap(), 17);
        let mut seen = Seen::default();
        valid.visit_child_field("stockSolid", &mut seen).unwrap();
        assert_eq!((seen.steps, seen.slot, seen.subset.as_str()), (1, "stockSolid", "brep"));
        assert!(ProcessFlowChild::try_wrap(child::<SemioFlowSnapshot>("s.stdio.semio", "v1", "flow")).is_ok());
    }
}
