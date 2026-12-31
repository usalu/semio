//! 🫧️ App-local gesture state of `s.nest.nest2d`: the copies being dragged and the measuring tape. Never part of the document, never shared.

//#region 🔖️Transient
/// 🫧️ `Nest2dEditor::Transient`. `drag_from` and `drag_to` are `[x, y]` layout millimetres; `measure` holds no, one or two points as `[x, y]` pairs; a non-empty
/// `turn` is the pivot `[x, y]` that makes the drag a rotation; `drop` is where a part dragged from the parts window hovers.
#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
#[artifact(extension = "nest2dtransient")]
#[artifact(id = "nest.nest2d.transient")]
#[dsl(layout = "lines")]
pub struct Nest2dTransient {
    pub drag_keys: Vec<String>,
    pub drag_linear_base: Vec<String>,
    pub drag_linear_distances: Vec<f64>,
    pub drag_from: Vec<f64>,
    pub drag_to: Vec<f64>,
    pub measure: Vec<f64>,
    pub turn: Vec<f64>,
    pub drop: Vec<f64>,
    pub projection_stock: Vec<String>,
    pub projection_copy: Vec<u32>,
    pub projection_fit: Vec<f64>,
    pub projection_offsets: Vec<f64>,
}

impl Nest2dTransient {
    /// ✋️ The layout offset of the running drag.
    pub fn drag_delta(&self) -> Option<[f64; 2]> {
        match (self.drag_from.as_slice(), self.drag_to.as_slice()) {
            ([fx, fy], [tx, ty]) if !self.drag_keys.is_empty() && self.turn.is_empty() => Some([tx - fx, ty - fy]),
            _ => None,
        }
    }

    /// 🔄️ Pivot, press and current point of the running rotation.
    pub fn turning(&self) -> Option<([f64; 2], [f64; 2], [f64; 2])> {
        match (self.turn.as_slice(), self.drag_from.as_slice(), self.drag_to.as_slice()) {
            ([px, py], [fx, fy], [tx, ty]) if !self.drag_keys.is_empty() => Some(([*px, *py], [*fx, *fy], [*tx, *ty])),
            _ => None,
        }
    }

    /// 📏️ The measured segment, when both ends are set.
    pub fn measured(&self) -> Option<([f64; 2], [f64; 2])> {
        match self.measure.as_slice() {
            [ax, ay, bx, by] => Some(([*ax, *ay], [*bx, *by])),
            _ => None,
        }
    }
}
//#endregion 🔖️Transient

impl pack::snapshot::ArtifactDsl for Nest2dTransient {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;
    fn envelope_id() -> &'static str {
        Self::__DSL_ENVELOPE_ID
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = match store::semio_format::split_text_preamble(text) {
            Ok((_, rest)) => rest,
            Err(_) => text,
        };
        if body.trim().is_empty() {
            return Ok(Self::default());
        }
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid envelope_id");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl pack::snapshot::ArtifactPack for Nest2dTransient {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if bytes.is_empty() {
            return Ok(Self::default());
        }
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {0}.pack v1, got {1} / Pack-Umschlag passt nicht: erwartet {0}.pack v1, erhalten {1}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if source.byte_len() == 0 {
            return Ok(Self::default());
        }
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {0}.pack v1, got {1} / Pack-Umschlag passt nicht: erwartet {0}.pack v1, erhalten {1}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}

impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Nest2dTransient {
    fn reference_snapshot_codec() -> Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>> {
        Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())
    }
}

/// 🔺️ Field-sparse diff of [`Nest2dTransient`]: each field is an optional absolute value.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Nest2dTransientDiff {
    pub drag_keys: Option<Vec<String>>,
    pub drag_linear_base: Option<Vec<String>>,
    pub drag_linear_distances: Option<Vec<f64>>,
    pub drag_from: Option<Vec<f64>>,
    pub drag_to: Option<Vec<f64>>,
    pub measure: Option<Vec<f64>>,
    pub turn: Option<Vec<f64>>,
    pub drop: Option<Vec<f64>>,
    pub projection_stock: Option<Vec<String>>,
    pub projection_copy: Option<Vec<u32>>,
    pub projection_fit: Option<Vec<f64>>,
    pub projection_offsets: Option<Vec<f64>>,
}

impl protocol::DiffAlgebra<Nest2dTransient> for Nest2dTransientDiff {
    fn is_empty(&self) -> bool {
        self.drag_keys.is_none() && self.drag_linear_base.is_none() && self.drag_linear_distances.is_none() && self.drag_from.is_none() && self.drag_to.is_none() && self.measure.is_none() && self.turn.is_none() && self.drop.is_none() && self.projection_stock.is_none() && self.projection_copy.is_none() && self.projection_fit.is_none() && self.projection_offsets.is_none()
    }
}

impl protocol::ColdDiffAlgebra<Nest2dTransient> for Nest2dTransientDiff {
    fn inverse(&self, base: &Nest2dTransient) -> Self {
        Self { drag_keys: self.drag_keys.as_ref().map(|_| base.drag_keys.clone()), drag_linear_base: self.drag_linear_base.as_ref().map(|_| base.drag_linear_base.clone()), drag_linear_distances: self.drag_linear_distances.as_ref().map(|_| base.drag_linear_distances.clone()), drag_from: self.drag_from.as_ref().map(|_| base.drag_from.clone()), drag_to: self.drag_to.as_ref().map(|_| base.drag_to.clone()), measure: self.measure.as_ref().map(|_| base.measure.clone()), turn: self.turn.as_ref().map(|_| base.turn.clone()), drop: self.drop.as_ref().map(|_| base.drop.clone()), projection_stock: self.projection_stock.as_ref().map(|_| base.projection_stock.clone()), projection_copy: self.projection_copy.as_ref().map(|_| base.projection_copy.clone()), projection_fit: self.projection_fit.as_ref().map(|_| base.projection_fit.clone()), projection_offsets: self.projection_offsets.as_ref().map(|_| base.projection_offsets.clone()) }
    }
}

impl protocol::MutationDiff<Nest2dTransient> for Nest2dTransientDiff {}

impl protocol::ColdMutationDiff<Nest2dTransient> for Nest2dTransientDiff {
    fn absorb(&mut self, later: Self) {
        if later.drag_linear_base.is_some() { self.drag_linear_base = later.drag_linear_base; }
        if later.drag_linear_distances.is_some() { self.drag_linear_distances = later.drag_linear_distances; }
        if later.drag_keys.is_some() {
            self.drag_keys = later.drag_keys;
        }
        if later.drag_from.is_some() {
            self.drag_from = later.drag_from;
        }
        if later.drag_to.is_some() {
            self.drag_to = later.drag_to;
        }
        if later.measure.is_some() {
            self.measure = later.measure;
        }
        if later.turn.is_some() {
            self.turn = later.turn;
        }
        if later.projection_stock.is_some() { self.projection_stock = later.projection_stock; }
        if later.projection_copy.is_some() { self.projection_copy = later.projection_copy; }
        if later.projection_fit.is_some() { self.projection_fit = later.projection_fit; }
        if later.projection_offsets.is_some() { self.projection_offsets = later.projection_offsets; }
        if later.drop.is_some() {
            self.drop = later.drop;
        }
    }

    fn apply(&self, unpublished: &mut Nest2dTransient, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let mut next = unpublished.clone();
        if let Some(value) = &self.drag_linear_base { next.drag_linear_base.clone_from(value); }
        if let Some(value) = &self.drag_linear_distances { next.drag_linear_distances.clone_from(value); }
        if let Some(value) = &self.drag_keys {
            next.drag_keys.clone_from(value);
        }
        if let Some(value) = &self.drag_from {
            next.drag_from.clone_from(value);
        }
        if let Some(value) = &self.drag_to {
            next.drag_to.clone_from(value);
        }
        if let Some(value) = &self.measure {
            next.measure.clone_from(value);
        }
        if let Some(value) = &self.turn {
            next.turn.clone_from(value);
        }
        if let Some(value) = &self.drop {
            next.drop.clone_from(value);
        }
        if let Some(value) = &self.projection_stock { next.projection_stock.clone_from(value); }
        if let Some(value) = &self.projection_copy { next.projection_copy.clone_from(value); }
        if let Some(value) = &self.projection_fit { next.projection_fit.clone_from(value); }
        if let Some(value) = &self.projection_offsets { next.projection_offsets.clone_from(value); }
        *unpublished = next;
        Ok(())
    }
}

#[path = "🧬️schema/🧬️mutations/🦀️.rs"]
pub mod mutations;
pub use mutations::*;

#[path = "🚪️io/🦀️.rs"]
pub mod io;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
