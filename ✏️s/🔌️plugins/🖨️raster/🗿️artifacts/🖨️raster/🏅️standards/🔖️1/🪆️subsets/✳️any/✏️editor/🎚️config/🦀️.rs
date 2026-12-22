//! 🎚️ Raster editing settings and selection state.

pub use crate::selection::RasterPixelSelection;
use protocol::Mutation;

#[path="📬️preparation/🦀️.rs"]
pub mod preparation;

#[path="🌱️initialization/🦀️.rs"]
pub mod initialization;

//#region 🔖️Config
#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
#[artifact(id = "raster.config")]
#[artifact(extension = "rastercfg")]
#[dsl(layout = "lines")]
#[derive(semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct RasterConfig {
    /// 🖌️ Brush diameter (px) — was `RasterPlayRuntime::brush_size`.
    pub brush_size: f64,
    /// 🖌️ Brush opacity (0..1) — was `RasterPlayRuntime::brush_opacity`.
    pub brush_opacity: f64,
    /// 🎨️ Session foreground color in hexadecimal RGB.
    pub brush_color: String,
    /// 🎨️ Session background color in hexadecimal RGB, exchanged with the foreground by swap.
    pub secondary_color: String,
    /// 🖌️ Solid fraction of the brush radius.
    pub brush_hardness: f64,
    pub paint_target: String,
    pub mask_value: u32,
    /// 🪣️ The bucket's colour tolerance (0..255): how far a pixel may differ from the clicked pixel and still flood.
    pub fill_tolerance: u32,
    /// 🪄️ Pixels by which grow and shrink move the selection edge and over which feather softens it.
    pub selection_radius: u32,
    pub filter_kind: String,
    pub filter_amount: f64,
    #[dsl(block)]
    pub image_grid: RasterImageGrid,
    #[dsl(block)]
    pub pixel_selection:Option<RasterPixelSelection>,

}

//#region 🔖️ArtifactCodec
/// 📜️ Handcrafted ArtifactDsl (P6): uses this type's `__dsl_*` helpers + parse/print, not derive emission.
impl pack::snapshot::ArtifactDsl for RasterConfig {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;
    fn envelope_id() -> &'static str {
        Self::__DSL_ENVELOPE_ID
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = match store::semio_format::split_text_preamble(text) {
            Ok((_, rest)) => rest,
            Err(_) => text,
        };
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid envelope_id");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

/// 📦️ Handcrafted ArtifactPack (P6): envelope-wrapped pack body via `__dsl_*` record lowering.
impl pack::snapshot::ArtifactPack for RasterConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|e| store::PackError::from(e.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for RasterConfig {
    fn native_pack_source(&self)->Option<store::os_store::serialization::OriginalSnapshotPackView<'_>>{Some(store::os_store::serialization::OriginalSnapshotPackView{source:self,spec:<Self as semio_framework_dsl_record::BorrowedDslRecord>::RECORD,envelope:<Self as pack::snapshot::ArtifactDsl>::envelope_id()})}
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl store::OriginalArtifactPackReceiving for RasterConfig{
    type Receiving=store::OriginalSnapshotRecordReceiving<Self>;
    fn original_pack_birth_demand()->semio_framework_value::RetirementDemand{semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<Self::Receiving>(),depth:1,..Default::default()}}
    fn admit_original_pack(source:&[u8],limits:protocol::PackLimits,native:&semio_framework_value::NativeDecodeControl<'_>,grant:semio_framework_value::RetainedCloneGrant)->Result<Option<(Self::Receiving,semio_framework_value::RetainedCloneProgress)>,semio_framework_value::ValueError>{Self::Receiving::admit(source,<Self as pack::snapshot::ArtifactDsl>::envelope_id(),limits,native,grant)}
}

//#endregion 🔖️ArtifactCodec

impl Default for RasterConfig {
    fn default() -> Self {
        Self { brush_size: 24.0, brush_opacity: 1.0, brush_color: "#2878dc".into(), secondary_color: "#ffffff".into(), brush_hardness: 1.0, paint_target:"pixels".into(),mask_value:255,fill_tolerance:24,selection_radius:4,filter_kind:"invert".into(),filter_amount:0.0,image_grid:RasterImageGrid::default(),pixel_selection:None }
    }
}

/// 🪄️ Admits a refinement radius the selection filters accept.
pub fn valid_selection_radius(value: u32) -> bool {
    (1..=crate::selection::refinement::RASTER_SELECTION_RADIUS_MAXIMUM).contains(&value)
}

/// 🎨️ Admits a complete RGB color without permissive CSS parsing.
pub fn valid_brush_color(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
}

impl RasterConfig {
    pub fn brush_rgba(&self) -> [u8; 4] {
        let value = u32::from_str_radix(self.brush_color.trim_start_matches('#'), 16).unwrap_or(0);
        [(value >> 16) as u8, (value >> 8) as u8, value as u8, 255]
    }
}

impl store::ConfigRecord for RasterConfig {}

/// 🧭️ Explicit set-or-clear of the optional pixel selection (an absent patch field leaves it untouched, `value: None` clears it).
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct RasterPixelSelectionSet {
    pub value: Option<RasterPixelSelection>,
}

/// 🔺️ Sparse delta of the session preferences: only the fields a mutation actually changes.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct RasterConfigDiff {
    #[value(skip_serializing_if = "Option::is_none")]
    pub brush_size: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub brush_opacity: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub brush_color: Option<String>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub secondary_color: Option<String>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub brush_hardness: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub paint_target: Option<String>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub mask_value: Option<u32>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub fill_tolerance: Option<u32>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub selection_radius: Option<u32>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub filter_kind: Option<String>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub filter_amount: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub image_grid: Option<RasterImageGrid>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub pixel_selection: Option<RasterPixelSelectionSet>,
}

impl protocol::MutationDiff<RasterConfig> for RasterConfigDiff {}

impl protocol::ColdMutationDiff<RasterConfig> for RasterConfigDiff {
    fn absorb(&mut self, other: Self) {
        macro_rules! take {
            ($field:ident) => {
                if other.$field.is_some() {
                    self.$field = other.$field;
                }
            };
        }
        take!(brush_size);
        take!(brush_opacity);
        take!(brush_color);
        take!(secondary_color);
        take!(brush_hardness);
        take!(paint_target);
        take!(mask_value);
        take!(fill_tolerance);
        take!(selection_radius);
        take!(filter_kind);
        take!(filter_amount);
        take!(image_grid);
        take!(pixel_selection);
    }

    fn apply(&self, unpublished: &mut RasterConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        *unpublished = RasterConfig {
            brush_size: self.brush_size.unwrap_or(base.brush_size),
            brush_opacity: self.brush_opacity.unwrap_or(base.brush_opacity),
            brush_color: self.brush_color.clone().unwrap_or_else(|| base.brush_color.clone()),
            secondary_color: self.secondary_color.clone().unwrap_or_else(|| base.secondary_color.clone()),
            brush_hardness: self.brush_hardness.unwrap_or(base.brush_hardness),
            paint_target: self.paint_target.clone().unwrap_or_else(|| base.paint_target.clone()),
            mask_value: self.mask_value.unwrap_or(base.mask_value),
            fill_tolerance: self.fill_tolerance.unwrap_or(base.fill_tolerance),
            selection_radius: self.selection_radius.unwrap_or(base.selection_radius),
            filter_kind: self.filter_kind.clone().unwrap_or_else(|| base.filter_kind.clone()),
            filter_amount: self.filter_amount.unwrap_or(base.filter_amount),
            image_grid: self.image_grid.clone().unwrap_or_else(|| base.image_grid.clone()),
            pixel_selection: self.pixel_selection.as_ref().map_or_else(|| base.pixel_selection.clone(), |set| set.value.clone()),
        };
        Ok(())
    }
}

impl protocol::DiffAlgebra<RasterConfig> for RasterConfigDiff {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl protocol::ColdDiffAlgebra<RasterConfig> for RasterConfigDiff {
    fn inverse(&self, base: &RasterConfig) -> Self {
        Self {
            brush_size: self.brush_size.map(|_| base.brush_size),
            brush_opacity: self.brush_opacity.map(|_| base.brush_opacity),
            brush_color: self.brush_color.as_ref().map(|_| base.brush_color.clone()),
            secondary_color: self.secondary_color.as_ref().map(|_| base.secondary_color.clone()),
            brush_hardness: self.brush_hardness.map(|_| base.brush_hardness),
            paint_target: self.paint_target.as_ref().map(|_| base.paint_target.clone()),
            mask_value: self.mask_value.map(|_| base.mask_value),
            fill_tolerance: self.fill_tolerance.map(|_| base.fill_tolerance),
            selection_radius: self.selection_radius.map(|_| base.selection_radius),
            filter_kind: self.filter_kind.as_ref().map(|_| base.filter_kind.clone()),
            filter_amount: self.filter_amount.map(|_| base.filter_amount),
            image_grid: self.image_grid.as_ref().map(|_| base.image_grid.clone()),
            pixel_selection: self.pixel_selection.as_ref().map(|_| RasterPixelSelectionSet { value: base.pixel_selection.clone() }),
        }
    }
}
//#endregion 🔖️Config

//#region 🔖️ConfigMutations
/// 🧮️ `RasterConfig`'s operation enum — one variant per settled interaction (mirrors the pre-B1 `RasterPlayRuntime` field
/// writes); each variant's diff carries only the fields it changes and its inverse is the absolute setter of the base values.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[derive(semio_framework_value::RetainedClone,semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub enum RasterConfigMutation {
    #[dsl(key = "brush-size")]
    SetBrushSize(SetBrushSizeEdit),
    #[dsl(key = "brush-opacity")]
    SetBrushOpacity(SetBrushOpacityEdit),
    #[dsl(key = "brush-color")]
    SetBrushColor(SetBrushColorEdit),
    #[dsl(key = "brush-hardness")]
    SetBrushHardness(SetBrushHardnessEdit),
    #[dsl(key = "paint-target")]
    SetPaintTarget(SetPaintTargetEdit),
    #[dsl(key = "mask-value")]
    SetMaskValue(SetMaskValueEdit),
    #[dsl(key = "pixel-selection")]
    SetPixelSelection(SetPixelSelectionEdit),
    #[dsl(key = "fill-tolerance")]
    SetFillTolerance(SetFillToleranceEdit),
    #[dsl(key = "filter-options")]
    SetFilterOptions(SetFilterOptionsEdit),
    #[dsl(key = "image-grid")]
    SetImageGrid(RasterImageGrid),
    #[dsl(key = "selection-radius")]
    SetSelectionRadius(SetSelectionRadiusEdit),
    #[dsl(key = "secondary-color")]
    SetSecondaryColor(SetSecondaryColorEdit),
}

/// 📐️ Intrinsic dimensions, crop origin and sampling staged for the next image-grid edit.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_schema::ArtifactSchema)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.raster.raster.imagegrid")]
#[derive(semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct RasterImageGrid {
    #[state(config)]
    pub x: u32,
    #[state(config)]
    pub y: u32,
    #[state(config)]
    pub width: u32,
    #[state(config)]
    pub height: u32,
    #[state(config)]
    pub bilinear: bool,
}

impl Default for RasterImageGrid {
    fn default() -> Self { Self { x: 0, y: 0, width: 512, height: 512, bilinear: false } }
}

semio_s_artifact_raster_raster_model::raster_native_default!(RasterImageGrid);

impl RasterImageGrid {
    pub fn valid(&self) -> bool { self.x <= 16_384 && self.y <= 16_384 && (1..=16_384).contains(&self.width) && (1..=16_384).contains(&self.height) }
}

/// 🌈️ Session filter choice and amount, changed atomically when choosing another filter.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[derive(semio_framework_value::RetainedClone,semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct SetFilterOptionsEdit {
    pub filter: String,
    pub amount: f64,
}

/// 🧯️ Session filter settings obey the same vocabulary and amount constraints as document filter edits.
pub fn valid_filter_options(filter: &str, amount: f64) -> bool {
    semio_s_artifact_raster_raster_mutations_pixels::apply_filter::invariant(&semio_s_artifact_raster_raster_mutations_pixels::apply_filter::ApplyFilter { layer_id: String::new(), filter: filter.into(), amount, selection: None }).is_ok()
}

/// 🎚️ The authoritative amount range of a known filter; an inner absence means no amount.
pub fn filter_range(filter: &str) -> Option<Option<(f64, f64)>> {
    semio_s_artifact_raster_raster_mutations_pixels::apply_filter::RASTER_FILTERS.iter().find(|(kind, _)| *kind == filter).map(|(_, range)| *range)
}

/// 📦️ `SetBrushSize` payload record, wire-identical to the former named variant.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[derive(semio_framework_value::RetainedClone,semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct SetBrushSizeEdit {
    pub value: f64,
}

/// 📦️ `SetBrushOpacity` payload record, wire-identical to the former named variant.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[derive(semio_framework_value::RetainedClone,semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct SetBrushOpacityEdit {
    pub value: f64,
}

/// 📦️ `SetBrushColor` payload record, wire-identical to the former named variant.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[derive(semio_framework_value::RetainedClone,semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct SetBrushColorEdit {
    pub value: String,
}

/// 📦️ `SetSecondaryColor` payload record.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[derive(semio_framework_value::RetainedClone,semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct SetSecondaryColorEdit {
    pub value: String,
}

/// 📦️ `SetBrushHardness` payload record, wire-identical to the former named variant.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[derive(semio_framework_value::RetainedClone,semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct SetBrushHardnessEdit {
    pub value: f64,
}

/// 📦️ `SetPaintTarget` payload record, wire-identical to the former named variant.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[derive(semio_framework_value::RetainedClone,semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct SetPaintTargetEdit {
    pub value: String,
}

/// 📦️ `SetMaskValue` payload record, wire-identical to the former named variant.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[derive(semio_framework_value::RetainedClone,semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct SetMaskValueEdit {
    pub value: u32,
}

/// 📦️ `SetPixelSelection` payload record, wire-identical to the former named variant.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[derive(semio_framework_value::RetainedClone,semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct SetPixelSelectionEdit {
    #[dsl(block)]
    pub selection: Option<RasterPixelSelection>,
}

/// 📦️ `SetFillTolerance` payload record, wire-identical to the former named variant.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[derive(semio_framework_value::RetainedClone,semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct SetFillToleranceEdit {
    pub value: u32,
}

/// 📦️ `SetSelectionRadius` payload record.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[derive(semio_framework_value::RetainedClone,semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct SetSelectionRadiusEdit {
    pub value: u32,
}

//#region 🔖️OpCodec
impl protocol::OpText for RasterConfigMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{} ", keyword);
            if line == keyword.as_str() || line.starts_with(&probe) {
                let record = semio_framework_dsl_record::parse(line, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,(format!("unknown mutation line '{line}'")).to_string(),semio_framework_diagnostic::TextSpan::at(1,1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(k, _)| k == &keyword).map(|(_, s)| *s).expect("variant spec must exist for its own keyword");
        semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline)
    }
}

/// 🎯️ Handcrafted OpBinary (P6).
impl protocol::OpBinary for RasterConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        const OP_BINARY_FORMAT: u8 = 1;
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let ordinal = variants.iter().position(|(k, _)| *k == keyword).ok_or(protocol::ProtocolError::Malformed { what: "op variant", offset: 0, detail: format!("keyword {keyword:?} is not a declared variant") })?;
        let spec = (variants[ordinal].1.ordinary)();
        let body = store::pack_rt::encode_record_body(&spec, &record, &store::PackEncodeOptions::default()).map_err(protocol::ProtocolError::from)?;
        let mut out = Vec::with_capacity(body.len() + 3);
        out.push(OP_BINARY_FORMAT);
        store::pack_rt::write_varint_u64(&mut out, ordinal as u64);
        out.extend_from_slice(&body);
        Ok(out)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        const OP_BINARY_FORMAT: u8 = 1;
        let mut reader = store::pack_rt::ByteReader::new(bytes);
        let format = reader.read_u8()?;
        if format != OP_BINARY_FORMAT {
            return Err(protocol::ProtocolError::Malformed { what: "op format", offset: 0, detail: format!("unsupported op format {format}") });
        }
        let ordinal = reader.read_varint_u64()?;
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let (keyword, spec_fn) = variants.get(ordinal as usize).ok_or(protocol::ProtocolError::Malformed { what: "op variant", offset: 1, detail: format!("ordinal {ordinal} out of range for {} declared variants", variants.len()) })?;
        let spec = (spec_fn.ordinary)();
        let body = &bytes[reader.position()..];
        let (record, _report) = store::pack_rt::decode_record_body(body, &spec, &store::PackDecodeOptions::default()).map_err(protocol::ProtocolError::from)?;
        <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record).map_err(|error| protocol::ProtocolError::Malformed { what: "op record", offset: reader.position() as u64, detail: error.to_string() })
    }
}
semio_os_kernel::original_ordinal_operation_receiving!(RasterConfigMutation);

//#endregion 🔖️OpCodec

impl Mutation<RasterConfig> for RasterConfigMutation {
    type Diff = RasterConfigDiff;

    /// 🧷️ Hand-written (no `dsl::Mutations` derive on this enum) — config authorities are session
    /// state, not document leaves, so the `owner` paths are registry metadata only.
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🖌️brush-size",
            semantic_kind: "set-brush-size",
            display_name: "Set Brush Size",
            emoji: "🖌️",
            aggregate_variant: "SetBrushSize",
            payload_schema: "🧬️schema/🔣️.json",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🌫️brush-opacity",
            semantic_kind: "set-brush-opacity",
            display_name: "Set Brush Opacity",
            emoji: "🌫️",
            aggregate_variant: "SetBrushOpacity",
            payload_schema: "🧬️schema/🔣️.json",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🎨️brush-color",
            semantic_kind: "set-brush-color",
            display_name: "Set Brush Color",
            emoji: "🎨️",
            aggregate_variant: "SetBrushColor",
            payload_schema: "🧬️schema/🔣️.json",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🖌️brush-hardness",
            semantic_kind: "set-brush-hardness",
            display_name: "Set Brush Hardness",
            emoji: "🖌️",
            aggregate_variant: "SetBrushHardness",
            payload_schema: "🧬️schema/🔣️.json",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🎭️paint-target",
            semantic_kind: "set-paint-target",
            display_name: "Set Paint Target",
            emoji: "🎭️",
            aggregate_variant: "SetPaintTarget",
            payload_schema: "🧬️schema/🔣️.json",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🎭️mask-value",
            semantic_kind: "set-mask-value",
            display_name: "Set Mask Value",
            emoji: "🎭️",
            aggregate_variant: "SetMaskValue",
            payload_schema: "🧬️schema/🔣️.json",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version:1,
            owner:"✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🎯️pixel-selection",
            semantic_kind:"set-pixel-selection",
            display_name:"Set Pixel Selection",
            emoji:"🎯️",
            aggregate_variant:"SetPixelSelection",
            payload_schema:"🧬️schema/🔣️.json",
            text_opcode:None,binary_tag:None,
            invertibility:protocol::MutationInvertibility::ExplicitMutation,
            diff_participation:protocol::MutationDiffParticipation::Detect,
            outcome_classes:&[protocol::MutationOutcomeClass::Applied],
            composition:protocol::MutationComposition::Atomic,
            required_language_surfaces:&[protocol::MutationLanguageSurface::Rust,protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🌊️fill-tolerance",
            semantic_kind: "set-fill-tolerance",
            display_name: "Set Fill Tolerance",
            emoji: "🌊️",
            aggregate_variant: "SetFillTolerance",
            payload_schema: "🧬️schema/🔣️.json",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🌈️filter-options",
            semantic_kind: "set-filter-options", display_name: "Set Filter Options", emoji: "🌈️", aggregate_variant: "SetFilterOptions",
            payload_schema: "🧬️schema/🔣️.json", text_opcode: None, binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/📐️image-grid",
            semantic_kind: "set-image-grid", display_name: "Set Image Grid", emoji: "📐️", aggregate_variant: "SetImageGrid",
            payload_schema: "🧬️schema/🔣️.json", text_opcode: None, binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🪄️selection-radius",
            semantic_kind: "set-selection-radius", display_name: "Set Selection Radius", emoji: "🪄️", aggregate_variant: "SetSelectionRadius",
            payload_schema: "🧬️schema/🔣️.json", text_opcode: None, binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🎨️secondary-color",
            semantic_kind: "set-secondary-color", display_name: "Set Secondary Color", emoji: "🎨️", aggregate_variant: "SetSecondaryColor",
            payload_schema: "🧬️schema/🔣️.json", text_opcode: None, binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
    ];

    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        match self {
            Self::SetBrushSize(_) => &Self::DESCRIPTORS[0],
            Self::SetBrushOpacity(_) => &Self::DESCRIPTORS[1],
            Self::SetBrushColor(_) => &Self::DESCRIPTORS[2],
            Self::SetBrushHardness(_) => &Self::DESCRIPTORS[3],
            Self::SetPaintTarget(_)=> &Self::DESCRIPTORS[4],
            Self::SetMaskValue(_)=> &Self::DESCRIPTORS[5],
            Self::SetPixelSelection(_)=> &Self::DESCRIPTORS[6],
            Self::SetFillTolerance(_) => &Self::DESCRIPTORS[7],
            Self::SetFilterOptions(_) => &Self::DESCRIPTORS[8],
            Self::SetImageGrid(_) => &Self::DESCRIPTORS[9],
            Self::SetSelectionRadius(_) => &Self::DESCRIPTORS[10],
            Self::SetSecondaryColor(_) => &Self::DESCRIPTORS[11],
        }
    }

    fn inverse_rows(&self) -> usize {
        match self {
            RasterConfigMutation::SetPaintTarget(_) => 2,
            _ => 1,
        }
    }
}

impl protocol::ColdMutation<RasterConfig> for RasterConfigMutation {
    type ReferenceDiff = RasterConfigDiff;
    fn diff(&self, base: &RasterConfig) -> protocol::MutationOutcome<RasterConfigDiff> {
        let mut diff = RasterConfigDiff::default();
        match self {
            RasterConfigMutation::SetBrushSize(SetBrushSizeEdit { value }) => {
                if value.is_finite() && (1.0..=2048.0).contains(value) && base.brush_size != *value {
                    diff.brush_size = Some(*value);
                }
            }
            RasterConfigMutation::SetBrushOpacity(SetBrushOpacityEdit { value }) => {
                if value.is_finite() && (0.0..=1.0).contains(value) && base.brush_opacity != *value {
                    diff.brush_opacity = Some(*value);
                }
            }
            RasterConfigMutation::SetBrushColor(SetBrushColorEdit { value }) => {
                if valid_brush_color(value) && base.brush_color != *value {
                    diff.brush_color = Some(value.clone());
                }
            }
            RasterConfigMutation::SetBrushHardness(SetBrushHardnessEdit { value }) => {
                if value.is_finite() && (0.0..=1.0).contains(value) && base.brush_hardness != *value {
                    diff.brush_hardness = Some(*value);
                }
            }
            RasterConfigMutation::SetPaintTarget(SetPaintTargetEdit { value }) => {
                if matches!(value.as_str(), "pixels" | "mask") && base.paint_target != *value {
                    diff.paint_target = Some(value.clone());
                    if base.pixel_selection.is_some() {
                        diff.pixel_selection = Some(RasterPixelSelectionSet { value: None });
                    }
                }
            }
            RasterConfigMutation::SetPixelSelection(SetPixelSelectionEdit { selection }) => {
                if selection.as_ref().is_none_or(|value| value.target == base.paint_target && value.validate().is_ok()) && base.pixel_selection != *selection {
                    diff.pixel_selection = Some(RasterPixelSelectionSet { value: selection.clone() });
                }
            }
            RasterConfigMutation::SetMaskValue(SetMaskValueEdit { value }) => {
                if *value <= 255 && base.mask_value != *value {
                    diff.mask_value = Some(*value);
                }
            }
            RasterConfigMutation::SetFillTolerance(SetFillToleranceEdit { value }) => {
                if *value <= 255 && base.fill_tolerance != *value {
                    diff.fill_tolerance = Some(*value);
                }
            }
            RasterConfigMutation::SetFilterOptions(SetFilterOptionsEdit { filter, amount }) => {
                if valid_filter_options(filter, *amount) {
                    if base.filter_kind != *filter { diff.filter_kind = Some(filter.clone()); }
                    if base.filter_amount != *amount { diff.filter_amount = Some(*amount); }
                }
            }
            RasterConfigMutation::SetImageGrid(grid) => {
                if grid.valid() && base.image_grid != *grid { diff.image_grid = Some(grid.clone()); }
            }
            RasterConfigMutation::SetSelectionRadius(SetSelectionRadiusEdit { value }) => {
                if valid_selection_radius(*value) && base.selection_radius != *value {
                    diff.selection_radius = Some(*value);
                }
            }
            RasterConfigMutation::SetSecondaryColor(SetSecondaryColorEdit { value }) => {
                if valid_brush_color(value) && base.secondary_color != *value {
                    diff.secondary_color = Some(value.clone());
                }
            }
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &RasterConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        Ok(match self {
            RasterConfigMutation::SetBrushSize(_) => vec![RasterConfigMutation::SetBrushSize(SetBrushSizeEdit { value: base.brush_size })],
            RasterConfigMutation::SetBrushOpacity(_) => vec![RasterConfigMutation::SetBrushOpacity(SetBrushOpacityEdit { value: base.brush_opacity })],
            RasterConfigMutation::SetBrushColor(_) => vec![RasterConfigMutation::SetBrushColor(SetBrushColorEdit { value: base.brush_color.clone() })],
            RasterConfigMutation::SetBrushHardness(_) => vec![RasterConfigMutation::SetBrushHardness(SetBrushHardnessEdit { value: base.brush_hardness })],
            RasterConfigMutation::SetPaintTarget(_) => vec![RasterConfigMutation::SetPaintTarget(SetPaintTargetEdit { value: base.paint_target.clone() }), RasterConfigMutation::SetPixelSelection(SetPixelSelectionEdit { selection: base.pixel_selection.clone() })],
            RasterConfigMutation::SetPixelSelection(_) => vec![RasterConfigMutation::SetPixelSelection(SetPixelSelectionEdit { selection: base.pixel_selection.clone() })],
            RasterConfigMutation::SetMaskValue(_) => vec![RasterConfigMutation::SetMaskValue(SetMaskValueEdit { value: base.mask_value })],
            RasterConfigMutation::SetFillTolerance(_) => vec![RasterConfigMutation::SetFillTolerance(SetFillToleranceEdit { value: base.fill_tolerance })],
            RasterConfigMutation::SetFilterOptions(_) => vec![RasterConfigMutation::SetFilterOptions(SetFilterOptionsEdit { filter: base.filter_kind.clone(), amount: base.filter_amount })],
            RasterConfigMutation::SetImageGrid(_) => vec![RasterConfigMutation::SetImageGrid(base.image_grid.clone())],
            RasterConfigMutation::SetSelectionRadius(_) => vec![RasterConfigMutation::SetSelectionRadius(SetSelectionRadiusEdit { value: base.selection_radius })],
            RasterConfigMutation::SetSecondaryColor(_) => vec![RasterConfigMutation::SetSecondaryColor(SetSecondaryColorEdit { value: base.secondary_color.clone() })],
        })
    }
}
//#endregion 🔖️ConfigMutations

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🪢️TaxonomyMounts
#[path = "🧬️schema/🦀️.rs"]
pub mod schema;
//#endregion 🪢️TaxonomyMounts
