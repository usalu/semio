//! 📐️ Shared admission of an unbound static ISO box.
use semio_s_artifact_norm_iso16757_model::part_2::{GeometryNode, GeometryObject};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BoxFault { Bindings, Shape, Dimensions, Missing, Invalid }

impl BoxFault {
    pub(crate) fn step_message(self) -> &'static str {
        match self {
            Self::Bindings => "STEP geometry does not support parameter bindings",
            Self::Shape => "STEP geometry requires a static root box",
            Self::Dimensions => "STEP geometry requires exactly three box dimensions",
            Self::Missing => "STEP geometry box dimension is missing",
            Self::Invalid => "positive finite box dimensions required",
        }
    }

    pub(crate) fn ifc_message(self) -> &'static str {
        match self {
            Self::Bindings => "IFC geometry receipt does not support parameter bindings",
            Self::Shape => "IFC geometry receipt requires a static root box",
            Self::Dimensions => "IFC geometry receipt requires exactly three box dimensions",
            Self::Missing => "IFC geometry box dimension is missing",
            Self::Invalid => "positive finite box dimensions required",
        }
    }
}

pub(crate) fn dimensions(object: &GeometryObject) -> Result<[f64; 3], BoxFault> {
    if !object.parameter_bindings.is_empty() { return Err(BoxFault::Bindings); }
    let Some(GeometryNode::Primitive { kind, parameters }) = &object.shape else { return Err(BoxFault::Shape); };
    if kind != "box" || parameters.len() != 3 { return Err(BoxFault::Dimensions); }
    let read = |name| parameters.get(name).copied().ok_or(BoxFault::Missing);
    let dimensions = [read("width")?, read("height")?, read("depth")?];
    if dimensions.iter().any(|value| !value.is_finite() || *value <= 0.0) { return Err(BoxFault::Invalid); }
    Ok(dimensions)
}


/// 📐️ Converts the documented width, height and depth into the spatial kernel's XYZ order.
pub(crate) fn xyz(object: &GeometryObject) -> Result<[f64; 3], BoxFault> {
    let [width, height, depth] = dimensions(object)?;
    Ok([width, depth, height])
}

/// 🔐️ Verifies the exact snapshot read and canonical operation authority for a geometry export.
pub(crate) fn authority(
    input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, semio_plugin::EditorApp<crate::Iso16757PlayApp>>,
    cx: &semio_framework_job::StepContext<'_>,
    messages: [&'static str; 5],
) -> Result<(), semio_framework_value::ValueError> {
    use semio_framework_value::{ValueError, ValueRefusalKind};
    let original = input.snapshot_read.original.ok_or_else(|| ValueError::literal(ValueRefusalKind::UnsupportedOwner, messages[0]))?;
    if !input.snapshot_read.source.is_some_and(|source| source.matches(cx)) { return Err(ValueError::invariant(messages[1])); }
    let read = original.try_borrow().map_err(|_| ValueError::invariant(messages[2]))?;
    let read = read.as_ref().ok_or_else(|| ValueError::invariant(messages[3]))?;
    if !std::ptr::eq(read.get(), input.snapshot) || !read.commit_authority_matches(input.operation.generation, input.operation.canonical_base_revision) { return Err(ValueError::invariant(messages[4])); }
    Ok(())
}
