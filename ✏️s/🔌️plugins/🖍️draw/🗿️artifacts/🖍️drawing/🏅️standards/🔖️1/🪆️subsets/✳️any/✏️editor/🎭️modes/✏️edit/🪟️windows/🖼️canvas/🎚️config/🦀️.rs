//! 🎚️ Persisted local navigation for one exact Drawing Canvas window.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::Fault;
use semio_s_artifact_draw_drawing_geometry::brush::BrushOptions;
use semio_s_artifact_draw_drawing_geometry::generators::GeneratorOptions;

/// 🖼️ The window kind of the canvas.
pub const DRAWING_PLAY_WINDOW_CANVAS: &str = "drawing-composite";

#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::NativeReceive, Clone, Debug, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(layout = "lines")]
#[artifact(id = "s.draw.drawing.canvas-window.config", extension = "drawingcanvaswindowcfg")]
pub struct DrawingCanvasWindowConfig {
    #[dsl(block)]
    pub viewport: store::Viewport2d,
    pub framed: bool,
    pub grid_visible: bool,
    pub grid_spacing: f64,
    pub rulers_visible: bool,
    pub fit_scope: String,
    pub fit_sequence: u64,
    pub snap_to_objects: bool,
    pub snap_to_grid: bool,
    pub corner_radius: f64,
    pub polygon_sides: f64,
    pub star_points: f64,
    pub star_inner_ratio: f64,
    pub arc_sweep: f64,
    pub spiral_turns: f64,
    pub brush_size: f64,
    pub brush_smoothing: f64,
    pub brush_thinning: f64,
    pub brush_thinning_restore: f64,
    pub eraser_size: f64,
    pub keep_tool_active: bool,
}

/// 🔲️ The grid spacing a new Canvas window starts with, in document units.
pub const DRAWING_GRID_SPACING_DEFAULT: f64 = 10.0;
/// 🔲️ The smallest and largest grid spacing a Canvas window accepts, in document units.
pub const DRAWING_GRID_SPACING_RANGE: std::ops::RangeInclusive<f64> = 1.0..=100_000.0;
/// 🖼️ What an explicit fit frames: the initial scene, the artboard, the artwork or the selection.
pub const DRAWING_FIT_SCOPES: [&str; 4] = ["scene", "artboard", "drawing", "selection"];

/// 🖌️ The brush and eraser parameters and their ranges: sizes are diameters in document units.
const BRUSH_PARAMETERS: [(&str, std::ops::RangeInclusive<f64>); 4] = [("brushSize", 0.5..=500.0), ("brushSmoothing", 0.0..=1.0), ("brushThinning", 0.0..=1.0), ("eraserSize", 1.0..=500.0)];

impl Default for DrawingCanvasWindowConfig {
    fn default() -> Self {
        Self { viewport: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 },framed: false,grid_visible: false,grid_spacing: DRAWING_GRID_SPACING_DEFAULT,rulers_visible: false,fit_scope: DRAWING_FIT_SCOPES[0].into(),fit_sequence: 0,snap_to_objects: true,snap_to_grid: false,corner_radius: 12.0,polygon_sides: 6.0,star_points: 5.0,star_inner_ratio: 0.5,arc_sweep: 270.0,spiral_turns: 3.0,brush_size: 12.0,brush_smoothing: 0.5,brush_thinning: 0.5,brush_thinning_restore: 0.5,eraser_size: 20.0,keep_tool_active: false }
    }
}

impl DrawingCanvasWindowConfig {
    /// 🧲️ The document-unit spacing snapping reads: the authored grid spacing while snapping to the grid, else `None`.
    pub fn snap_grid_spacing(&self) -> Option<f64> {
        (self.snap_to_grid && DRAWING_GRID_SPACING_RANGE.contains(&self.grid_spacing)).then_some(self.grid_spacing)
    }

    /// 🎚️ The local parameters of the generated shape tools.
    pub fn generator_options(&self) -> GeneratorOptions {
        GeneratorOptions { corner_radius: self.corner_radius, polygon_sides: self.polygon_sides, star_points: self.star_points, star_inner_ratio: self.star_inner_ratio, arc_sweep: self.arc_sweep, spiral_turns: self.spiral_turns }.normalized()
    }

    /// 🎛️ Switches a switchable tool option off, or on at the strength it had when it was last switched off; `None` for an option without a switch.
    pub fn with_tool_switch(mut self, option: &str, on: bool) -> Option<Self> {
        if option != "brushThinning" { return None; }
        if on {
            self.brush_thinning = if self.brush_thinning_restore > 0.0 { self.brush_thinning_restore } else { Self::default().brush_thinning };
        } else {
            if self.brush_thinning > 0.0 { self.brush_thinning_restore = self.brush_thinning; }
            self.brush_thinning = 0.0;
        }
        Some(self)
    }

    /// 🖌️ The local parameters of the brush.
    pub fn brush_options(&self) -> BrushOptions {
        BrushOptions { size: self.brush_size, smoothing: self.brush_smoothing, thinning: self.brush_thinning }
    }

    /// 🎚️ These options with one named shape parameter set inside its range, `None` for an unknown name or a value that is not finite.
    pub fn with_tool_option(mut self, option: &str, value: f64) -> Option<Self> {
        if let Some(index) = BRUSH_PARAMETERS.iter().position(|(name, _)| *name == option) {
            let range = &BRUSH_PARAMETERS[index].1;
            if value.is_finite() {
                *[&mut self.brush_size, &mut self.brush_smoothing, &mut self.brush_thinning, &mut self.eraser_size][index] = value.clamp(*range.start(), *range.end());
            }
            return value.is_finite().then_some(self);
        }
        let field = match option {
            "cornerRadius" => &mut self.corner_radius,
            "polygonSides" => &mut self.polygon_sides,
            "starPoints" => &mut self.star_points,
            "starInnerRatio" => &mut self.star_inner_ratio,
            "arcSweep" => &mut self.arc_sweep,
            "spiralTurns" => &mut self.spiral_turns,
            _ => return None,
        };
        if !value.is_finite() {
            return None;
        }
        *field = value;
        let options = self.generator_options();
        Some(Self { corner_radius: options.corner_radius, polygon_sides: options.polygon_sides, star_points: options.star_points, star_inner_ratio: options.star_inner_ratio, arc_sweep: options.arc_sweep, spiral_turns: options.spiral_turns, ..self })
    }
}

/// 🔺️ Sparse delta of the persisted navigation: only the fields a mutation actually changes.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct DrawingCanvasWindowConfigDiff {
    #[value(skip_serializing_if = "Option::is_none")]
    pub viewport: Option<store::Viewport2d>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub framed: Option<bool>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub grid_visible: Option<bool>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub grid_spacing: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub rulers_visible: Option<bool>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub fit_scope: Option<String>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub fit_sequence: Option<u64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub snap_to_objects: Option<bool>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub snap_to_grid: Option<bool>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub corner_radius: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub polygon_sides: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub star_points: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub star_inner_ratio: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub arc_sweep: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub spiral_turns: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub brush_size: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub brush_smoothing: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub brush_thinning: Option<f64>,
    pub brush_thinning_restore: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub eraser_size: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub keep_tool_active: Option<bool>,
}

impl store::ConfigRecord for DrawingCanvasWindowConfig {}

impl protocol::MutationDiff<DrawingCanvasWindowConfig> for DrawingCanvasWindowConfigDiff {}

impl protocol::ColdMutationDiff<DrawingCanvasWindowConfig> for DrawingCanvasWindowConfigDiff {
    fn absorb(&mut self, other: Self) {
        if other.viewport.is_some() {
            self.viewport = other.viewport;
        }
        if other.framed.is_some() {
            self.framed = other.framed;
        }
        if other.grid_visible.is_some() {
            self.grid_visible = other.grid_visible;
        }
        if other.grid_spacing.is_some() {
            self.grid_spacing = other.grid_spacing;
        }
        if other.rulers_visible.is_some() {
            self.rulers_visible = other.rulers_visible;
        }
        if other.fit_scope.is_some() {
            self.fit_scope = other.fit_scope;
        }
        if other.fit_sequence.is_some() {
            self.fit_sequence = other.fit_sequence;
        }
        if other.snap_to_objects.is_some() {
            self.snap_to_objects = other.snap_to_objects;
        }
        if other.snap_to_grid.is_some() {
            self.snap_to_grid = other.snap_to_grid;
        }
        if other.corner_radius.is_some() {
            self.corner_radius = other.corner_radius;
        }
        if other.polygon_sides.is_some() {
            self.polygon_sides = other.polygon_sides;
        }
        if other.star_points.is_some() {
            self.star_points = other.star_points;
        }
        if other.star_inner_ratio.is_some() {
            self.star_inner_ratio = other.star_inner_ratio;
        }
        if other.arc_sweep.is_some() {
            self.arc_sweep = other.arc_sweep;
        }
        if other.spiral_turns.is_some() {
            self.spiral_turns = other.spiral_turns;
        }
        if other.brush_size.is_some() {
            self.brush_size = other.brush_size;
        }
        if other.brush_smoothing.is_some() {
            self.brush_smoothing = other.brush_smoothing;
        }
        if other.brush_thinning.is_some() {
            self.brush_thinning = other.brush_thinning;
        }
        if other.brush_thinning_restore.is_some() {
            self.brush_thinning_restore = other.brush_thinning_restore;
        }
        if other.eraser_size.is_some() {
            self.eraser_size = other.eraser_size;
        }
        if other.keep_tool_active.is_some() {
            self.keep_tool_active = other.keep_tool_active;
        }
    }

    fn apply(&self, unpublished: &mut DrawingCanvasWindowConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        *unpublished = DrawingCanvasWindowConfig { viewport: self.viewport.clone().unwrap_or_else(|| base.viewport.clone()), framed: self.framed.unwrap_or(base.framed), grid_visible: self.grid_visible.unwrap_or(base.grid_visible), grid_spacing: self.grid_spacing.unwrap_or(base.grid_spacing), rulers_visible: self.rulers_visible.unwrap_or(base.rulers_visible), fit_scope: self.fit_scope.clone().unwrap_or_else(|| base.fit_scope.clone()), fit_sequence: self.fit_sequence.unwrap_or(base.fit_sequence), snap_to_objects: self.snap_to_objects.unwrap_or(base.snap_to_objects), snap_to_grid: self.snap_to_grid.unwrap_or(base.snap_to_grid), corner_radius: self.corner_radius.unwrap_or(base.corner_radius), polygon_sides: self.polygon_sides.unwrap_or(base.polygon_sides), star_points: self.star_points.unwrap_or(base.star_points), star_inner_ratio: self.star_inner_ratio.unwrap_or(base.star_inner_ratio), arc_sweep: self.arc_sweep.unwrap_or(base.arc_sweep), spiral_turns: self.spiral_turns.unwrap_or(base.spiral_turns), brush_size: self.brush_size.unwrap_or(base.brush_size), brush_smoothing: self.brush_smoothing.unwrap_or(base.brush_smoothing), brush_thinning: self.brush_thinning.unwrap_or(base.brush_thinning), brush_thinning_restore: self.brush_thinning_restore.unwrap_or(base.brush_thinning_restore), eraser_size: self.eraser_size.unwrap_or(base.eraser_size), keep_tool_active: self.keep_tool_active.unwrap_or(base.keep_tool_active) };
        Ok(())
    }
}

impl protocol::DiffAlgebra<DrawingCanvasWindowConfig> for DrawingCanvasWindowConfigDiff {
    fn is_empty(&self) -> bool {
        self.viewport.is_none() && self.framed.is_none() && self.grid_visible.is_none() && self.grid_spacing.is_none() && self.rulers_visible.is_none() && self.fit_scope.is_none() && self.fit_sequence.is_none() && self.snap_to_objects.is_none() && self.snap_to_grid.is_none() && self.corner_radius.is_none() && self.polygon_sides.is_none() && self.star_points.is_none() && self.star_inner_ratio.is_none() && self.arc_sweep.is_none() && self.spiral_turns.is_none() && self.brush_size.is_none() && self.brush_smoothing.is_none() && self.brush_thinning.is_none() && self.brush_thinning_restore.is_none() && self.eraser_size.is_none() && self.keep_tool_active.is_none()
    }
}

impl protocol::ColdDiffAlgebra<DrawingCanvasWindowConfig> for DrawingCanvasWindowConfigDiff {
    fn inverse(&self, base: &DrawingCanvasWindowConfig) -> Self {
        Self { viewport: self.viewport.as_ref().map(|_| base.viewport.clone()), framed: self.framed.map(|_| base.framed), grid_visible: self.grid_visible.map(|_| base.grid_visible), grid_spacing: self.grid_spacing.map(|_| base.grid_spacing), rulers_visible: self.rulers_visible.map(|_| base.rulers_visible), fit_scope: self.fit_scope.as_ref().map(|_| base.fit_scope.clone()), fit_sequence: self.fit_sequence.map(|_| base.fit_sequence), snap_to_objects: self.snap_to_objects.map(|_| base.snap_to_objects), snap_to_grid: self.snap_to_grid.map(|_| base.snap_to_grid), corner_radius: self.corner_radius.map(|_| base.corner_radius), polygon_sides: self.polygon_sides.map(|_| base.polygon_sides), star_points: self.star_points.map(|_| base.star_points), star_inner_ratio: self.star_inner_ratio.map(|_| base.star_inner_ratio), arc_sweep: self.arc_sweep.map(|_| base.arc_sweep), spiral_turns: self.spiral_turns.map(|_| base.spiral_turns), brush_size: self.brush_size.map(|_| base.brush_size), brush_smoothing: self.brush_smoothing.map(|_| base.brush_smoothing), brush_thinning: self.brush_thinning.map(|_| base.brush_thinning), brush_thinning_restore: self.brush_thinning_restore.map(|_| base.brush_thinning_restore), eraser_size: self.eraser_size.map(|_| base.eraser_size), keep_tool_active: self.keep_tool_active.map(|_| base.keep_tool_active) }
    }
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "kebab-case")]
pub enum DrawingCanvasWindowConfigMutation {
    Set(DrawingCanvasWindowConfigSet),
}

/// 🎚️ Payload record of the one set mutation; its fields are the wire fields of the tagged `set` variant.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DrawingCanvasWindowConfigSet {
    pub viewport: store::Viewport2d,
    pub framed: bool,
    pub grid_visible: bool,
    pub grid_spacing: f64,
    pub rulers_visible: bool,
    pub fit_scope: String,
    pub fit_sequence: u64,
    pub snap_to_objects: bool,
    pub snap_to_grid: bool,
    pub corner_radius: f64,
    pub polygon_sides: f64,
    pub star_points: f64,
    pub star_inner_ratio: f64,
    pub arc_sweep: f64,
    pub spiral_turns: f64,
    pub brush_size: f64,
    pub brush_smoothing: f64,
    pub brush_thinning: f64,
    pub brush_thinning_restore: f64,
    pub eraser_size: f64,
    pub keep_tool_active: bool,
}

impl semio_plugin::WindowConfigApplyMutation<DrawingCanvasWindowConfig> for DrawingCanvasWindowConfigMutation {
    fn exchange(self, post: &mut DrawingCanvasWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        Ok(match self {
            Self::Set(DrawingCanvasWindowConfigSet { viewport, framed, grid_visible, grid_spacing, rulers_visible, fit_scope, fit_sequence, snap_to_objects, snap_to_grid, corner_radius, polygon_sides, star_points, star_inner_ratio, arc_sweep, spiral_turns, brush_size, brush_smoothing, brush_thinning, brush_thinning_restore, eraser_size, keep_tool_active }) => Self::Set(DrawingCanvasWindowConfigSet { viewport: std::mem::replace(&mut post.viewport, viewport), framed: std::mem::replace(&mut post.framed, framed), grid_visible: std::mem::replace(&mut post.grid_visible, grid_visible), grid_spacing: std::mem::replace(&mut post.grid_spacing, grid_spacing), rulers_visible: std::mem::replace(&mut post.rulers_visible, rulers_visible), fit_scope: std::mem::replace(&mut post.fit_scope, fit_scope), fit_sequence: std::mem::replace(&mut post.fit_sequence, fit_sequence), snap_to_objects: std::mem::replace(&mut post.snap_to_objects, snap_to_objects), snap_to_grid: std::mem::replace(&mut post.snap_to_grid, snap_to_grid), corner_radius: std::mem::replace(&mut post.corner_radius, corner_radius), polygon_sides: std::mem::replace(&mut post.polygon_sides, polygon_sides), star_points: std::mem::replace(&mut post.star_points, star_points), star_inner_ratio: std::mem::replace(&mut post.star_inner_ratio, star_inner_ratio), arc_sweep: std::mem::replace(&mut post.arc_sweep, arc_sweep), spiral_turns: std::mem::replace(&mut post.spiral_turns, spiral_turns), brush_size: std::mem::replace(&mut post.brush_size, brush_size), brush_smoothing: std::mem::replace(&mut post.brush_smoothing, brush_smoothing), brush_thinning: std::mem::replace(&mut post.brush_thinning, brush_thinning), brush_thinning_restore: std::mem::replace(&mut post.brush_thinning_restore, brush_thinning_restore), eraser_size: std::mem::replace(&mut post.eraser_size, eraser_size), keep_tool_active: std::mem::replace(&mut post.keep_tool_active, keep_tool_active) }),
        })
    }
    fn admissible(&self) -> bool {
        match self {
            Self::Set(DrawingCanvasWindowConfigSet { viewport, grid_spacing, fit_scope, corner_radius, polygon_sides, star_points, star_inner_ratio, arc_sweep, spiral_turns, brush_size, brush_smoothing, brush_thinning, brush_thinning_restore, eraser_size, .. }) => {
                let options = GeneratorOptions { corner_radius: *corner_radius, polygon_sides: *polygon_sides, star_points: *star_points, star_inner_ratio: *star_inner_ratio, arc_sweep: *arc_sweep, spiral_turns: *spiral_turns };
                viewport.validate().is_ok() && options == options.normalized() && BRUSH_PARAMETERS.iter().zip([brush_size, brush_smoothing, brush_thinning, eraser_size]).all(|((_, range), value)| range.contains(value)) && (0.0..=1.0).contains(brush_thinning_restore) && DRAWING_GRID_SPACING_RANGE.contains(grid_spacing) && DRAWING_FIT_SCOPES.contains(&fit_scope.as_str())
            }
        }
    }
}

impl protocol::Mutation<DrawingCanvasWindowConfig> for DrawingCanvasWindowConfigMutation {
    type Diff = DrawingCanvasWindowConfigDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🎚️config",
        semantic_kind: "set-window-config",
        display_name: "Set Drawing Canvas Window Configuration",
        emoji: "🎚️",
        aggregate_variant: "Set",
        payload_schema: "drawing.canvas-window.config",
        text_opcode: None,
        binary_tag: None,
        invertibility: protocol::MutationInvertibility::ExplicitMutation,
        diff_participation: protocol::MutationDiffParticipation::Detect,
        outcome_classes: &[protocol::MutationOutcomeClass::Applied],
        composition: protocol::MutationComposition::Atomic,
        required_language_surfaces: &[
            protocol::MutationLanguageSurface::Rust,
            protocol::MutationLanguageSurface::Typescript,
            protocol::MutationLanguageSurface::JsonSchema,
            protocol::MutationLanguageSurface::Graphql,
            protocol::MutationLanguageSurface::Protobuf,
        ],
    }];

    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor { &Self::DESCRIPTORS[0] }
}

impl protocol::ColdMutation<DrawingCanvasWindowConfig> for DrawingCanvasWindowConfigMutation {
    type ReferenceDiff = DrawingCanvasWindowConfigDiff;
    fn diff(&self, base: &DrawingCanvasWindowConfig) -> protocol::MutationOutcome<Self::ReferenceDiff> {
        match self {
            Self::Set(DrawingCanvasWindowConfigSet { viewport, framed, grid_visible, grid_spacing, rulers_visible, fit_scope, fit_sequence, snap_to_objects, snap_to_grid, corner_radius, polygon_sides, star_points, star_inner_ratio, arc_sweep, spiral_turns, brush_size, brush_smoothing, brush_thinning, brush_thinning_restore, eraser_size, keep_tool_active }) => protocol::MutationOutcome::new(DrawingCanvasWindowConfigDiff {
                corner_radius: (base.corner_radius != *corner_radius).then_some(*corner_radius),
                polygon_sides: (base.polygon_sides != *polygon_sides).then_some(*polygon_sides),
                star_points: (base.star_points != *star_points).then_some(*star_points),
                star_inner_ratio: (base.star_inner_ratio != *star_inner_ratio).then_some(*star_inner_ratio),
                arc_sweep: (base.arc_sweep != *arc_sweep).then_some(*arc_sweep),
                spiral_turns: (base.spiral_turns != *spiral_turns).then_some(*spiral_turns),
                brush_size: (base.brush_size != *brush_size).then_some(*brush_size),
                brush_smoothing: (base.brush_smoothing != *brush_smoothing).then_some(*brush_smoothing),
                brush_thinning: (base.brush_thinning != *brush_thinning).then_some(*brush_thinning),
                brush_thinning_restore: (base.brush_thinning_restore != *brush_thinning_restore).then_some(*brush_thinning_restore),
                eraser_size: (base.eraser_size != *eraser_size).then_some(*eraser_size),
                keep_tool_active: (base.keep_tool_active != *keep_tool_active).then_some(*keep_tool_active),

                viewport: (&base.viewport != viewport).then(|| viewport.clone()),
                framed: (base.framed != *framed).then_some(*framed),
                grid_visible: (base.grid_visible != *grid_visible).then_some(*grid_visible),
                grid_spacing: (base.grid_spacing != *grid_spacing).then_some(*grid_spacing),
                rulers_visible: (base.rulers_visible != *rulers_visible).then_some(*rulers_visible),
                fit_scope: (&base.fit_scope != fit_scope).then(|| fit_scope.clone()),
                fit_sequence: (base.fit_sequence != *fit_sequence).then_some(*fit_sequence),
                snap_to_objects: (base.snap_to_objects != *snap_to_objects).then_some(*snap_to_objects),
                snap_to_grid: (base.snap_to_grid != *snap_to_grid).then_some(*snap_to_grid),
            }),
        }
    }
    fn inverse(&self, base: &DrawingCanvasWindowConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        Ok(vec![Self::Set(DrawingCanvasWindowConfigSet { viewport: base.viewport.clone(), framed: base.framed, grid_visible: base.grid_visible, grid_spacing: base.grid_spacing, rulers_visible: base.rulers_visible, fit_scope: base.fit_scope.clone(), fit_sequence: base.fit_sequence, snap_to_objects: base.snap_to_objects, snap_to_grid: base.snap_to_grid, corner_radius: base.corner_radius, polygon_sides: base.polygon_sides, star_points: base.star_points, star_inner_ratio: base.star_inner_ratio, arc_sweep: base.arc_sweep, spiral_turns: base.spiral_turns, brush_size: base.brush_size, brush_smoothing: base.brush_smoothing, brush_thinning: base.brush_thinning, brush_thinning_restore: base.brush_thinning_restore, eraser_size: base.eraser_size, keep_tool_active: base.keep_tool_active })])
    }
}

/// 📜️ Record-backed text form — the derived `__dsl_spec` grammar inside this window kind's semio
/// text envelope, the same shape every sibling window config prints.
impl pack::snapshot::ArtifactDsl for DrawingCanvasWindowConfig {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;
    fn envelope_id() -> &'static str {
        Self::__DSL_ENVELOPE_ID
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = store::semio_format::split_text_preamble(text).map_or(text, |(_, body)| body);
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid Drawing canvas window envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

/// 🎒️ Record-backed pack form. `record_spec` is what the retained window-config loader reads to
/// decode a mounted pack field-by-field; returning `None` here would fail every retained load of
/// this window kind with `WindowConfigPackLoadDiagnostic::TypedState`.
impl pack::snapshot::ArtifactPack for DrawingCanvasWindowConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let body = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &body))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for DrawingCanvasWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving for DrawingCanvasWindowConfig {
    type Receiving = store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving<Self>;

    fn original_pack_birth_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self::Receiving>(), depth: 1, ..Default::default() }
    }

    fn admit_original_pack(source: &[u8], limits: protocol::PackLimits, native: &semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<(Self::Receiving, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}

impl protocol::OpText for DrawingCanvasWindowConfigMutation {
    fn print_op(&self) -> String { semio_framework_pack_json::to_json_string(self) }
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        semio_framework_pack_json::from_json_str(line, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1)))
    }
}

semio_os_kernel::original_pack_value_operation_receiving!(DrawingCanvasWindowConfigMutation);

semio_os_kernel::field_set_mutations_binary!(DrawingCanvasWindowConfigMutation);

pub struct DrawingCanvasWindowConfigOwner;

impl semio_plugin::WindowConfigOwner for DrawingCanvasWindowConfigOwner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = super::DRAWING_PLAY_WINDOW_CANVAS;
    const SCHEMA: &'static str = "drawing.canvas-window.config";
    const MAXIMUM_PUBLICATION_BYTES: usize = 4_096;
    type State = DrawingCanvasWindowConfig;
    type Mutation = DrawingCanvasWindowConfigMutation;

    fn native_pair_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_plugin::window_config_native_pair_demands::<Self::State>())
    }

    fn admit_native_pair(pack: &[u8], spr: &[u8], pack_limits: protocol::PackLimits, history_limits: store::os_store::codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits, native: &mut semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant, output: &mut Option<Box<dyn semio_plugin::WindowConfigNativePairReceiving<Self::State>>>) -> Result<semio_framework_value::RetainedCloneProgress, store::os_store::codec_registry::native_snapshot::OriginalArtifactPairFailure> {
        semio_plugin::admit_window_config_native_pair::<Self::State>(pack, spr, pack_limits, history_limits, native, grant, output)
    }

    fn native_operation_wire() -> store::os_store::ArtifactOperationWire<Self::Mutation> {
        store::os_store::ArtifactOperationWire::canonical().with_original_pack_value_receiving()
    }

    type Edit = semio_plugin::WindowConfigApplyEdit<DrawingCanvasWindowConfig, DrawingCanvasWindowConfigMutation>;
    const MAXIMUM_PREPARATION_DEPTH: usize = 64;
    fn build_retained_edit() -> std::sync::Arc<Self::Edit> { std::sync::Arc::new(semio_plugin::WindowConfigApplyEdit::new()) }
    fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand { semio_plugin::bounded_window_config_preparation_source_birth::<Self>() }
    fn build_store_owners(grant: semio_framework_value::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>, semio_framework_value::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_store_owners::<Self>(grant) }
    fn build_one_item_preparation_factory() -> std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_preparation_factory::<Self>() }
    fn store_disposer_birth() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        semio_plugin::bounded_window_config_store_disposer_birth::<Self>()
    }
    fn build_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> { semio_plugin::bounded_window_config_store_disposer::<Self>() }
}

pub fn register(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), semio_plugin::Fault> {
    registry.register::<DrawingCanvasWindowConfigOwner>()
}

pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> DrawingCanvasWindowConfig {
    view.window::<DrawingCanvasWindowConfigOwner>().cloned().unwrap_or_default()
}

pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> DrawingCanvasWindowConfig {
    snapshot
        .filter(|snapshot| snapshot.window_kind_id() == super::DRAWING_PLAY_WINDOW_CANVAS)
        .and_then(|snapshot| snapshot.get::<DrawingCanvasWindowConfigOwner>())
        .cloned()
        .unwrap_or_default()
}

pub fn addressed(view: &semio_plugin::ViewModel, config: DrawingCanvasWindowConfig) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-canvas-window-required"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-canvas-window-stale"))?;
    if kind != super::DRAWING_PLAY_WINDOW_CANVAS {
        return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-canvas-window-kind-required"));
    }
    Ok(semio_plugin::WindowConfigMutation::of::<DrawingCanvasWindowConfigOwner>(id, DrawingCanvasWindowConfigMutation::Set(DrawingCanvasWindowConfigSet { viewport: config.viewport, framed: config.framed, grid_visible: config.grid_visible, grid_spacing: config.grid_spacing, rulers_visible: config.rulers_visible, fit_scope: config.fit_scope, fit_sequence: config.fit_sequence, snap_to_objects: config.snap_to_objects, snap_to_grid: config.snap_to_grid, corner_radius: config.corner_radius, polygon_sides: config.polygon_sides, star_points: config.star_points, star_inner_ratio: config.star_inner_ratio, arc_sweep: config.arc_sweep, spiral_turns: config.spiral_turns, brush_size: config.brush_size, brush_smoothing: config.brush_smoothing, brush_thinning: config.brush_thinning, brush_thinning_restore: config.brush_thinning_restore, eraser_size: config.eraser_size, keep_tool_active: config.keep_tool_active })))
}
