//! 🫥️ Group alpha: CSS `opacity` as a real group. Every layer from the begin layer up to the next layer outside the group carries the innermost group (groups nest to [`GROUP_ALPHA_DEPTH`] levels; a layer back in the parent after an inner group carries the parent); the prepared encoder paints those layers (and their glass and shared borders) into one pooled offscreen target and composites it once with the group alpha, so overlapping children are not individually faded. See [`super`].

use super::*;

/// 🪜️ How deep group-alpha groups nest; a deeper group is refused like a full-alpha one.
pub const GROUP_ALPHA_DEPTH: usize = 12;

#[path = "🗺️scope-plan/🦀️.rs"]
mod scope_plan;
pub use scope_plan::{scope_filter_factor, scope_frame, scope_picture_use, ScopePictureUse, ScopeFrame, ScopePool, ScopeSize, ScopeTextureKind, SCOPE_BUDGET_BYTES, SCOPE_TEXTURE_STEP};

/// 🎨️ How a compositing scope meets its backdrop (CSS Compositing and Blending Level 1); the two mask blends keep the backdrop only where the scope covers it. The discriminant is the shader's blend code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScopeBlend {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
    HardLight,
    SoftLight,
    Difference,
    Exclusion,
    Hue,
    Saturation,
    Color,
    Luminosity,
    MaskAlpha,
    MaskLuminance,
}

impl ScopeBlend {
    /// 🔤️ The blend a wire name states, source-over for an unknown one.
    pub fn of(name: &str) -> Self {
        match name {
            "multiply" => Self::Multiply,
            "screen" => Self::Screen,
            "overlay" => Self::Overlay,
            "darken" => Self::Darken,
            "lighten" => Self::Lighten,
            "colorDodge" => Self::ColorDodge,
            "colorBurn" => Self::ColorBurn,
            "hardLight" => Self::HardLight,
            "softLight" => Self::SoftLight,
            "difference" => Self::Difference,
            "exclusion" => Self::Exclusion,
            "hue" => Self::Hue,
            "saturation" => Self::Saturation,
            "color" => Self::Color,
            "luminosity" => Self::Luminosity,
            "maskAlpha" => Self::MaskAlpha,
            "maskLuminance" => Self::MaskLuminance,
            _ => Self::Normal,
        }
    }

    /// 🎭️ Whether a scope with this blend paints nothing and only keeps the backdrop where it covers it.
    pub const fn masks(self) -> bool {
        matches!(self, Self::MaskAlpha | Self::MaskLuminance)
    }
}

/// 🌒️ A drop shadow in logical pixels: offset, Gaussian standard deviation and straight sRGB colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScopeShadow {
    pub offset: [f32; 2],
    pub sigma: f32,
    pub color: [f32; 4],
}

/// 🌫️ The filters of a scope in logical pixels: blur first, then the shadow cast from the blurred picture and painted under it. `interactive` asks for a coarser picture while a gesture runs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScopeEffect {
    pub blur: f32,
    pub shadow: Option<ScopeShadow>,
    pub interactive: bool,
}

/// 🖼️ What a sized compositing scope adds to a group: the logical rectangle `[x, y, width, height]` its texture covers, its blend and its filters. A non-zero `revision` names the content independently of where it lies, so its filtered picture is reused while it only moves; `settling` lets a zoom show that picture stretched until it rests.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompositeScope {
    pub region: [f32; 4],
    pub blend: ScopeBlend,
    pub effect: Option<ScopeEffect>,
    pub revision: u64,
    pub settling: bool,
}

/// 🔖️ Proof that [`DrawList::begin_scope`] ran, holding the scissors the scope took out of the way.
#[derive(Debug)]
pub struct ScopeMark {
    mark: GroupAlphaMark,
    scissors: Vec<ScissorRect>,
}

impl ScopeMark {
    /// ✅️ Whether the scope opened; a refused one leaves paint in the enclosing target.
    pub fn opened(&self) -> bool {
        self.mark.0
    }
}

/// 🫥️ The group a layer belongs to: its alpha, the logical clip its composite covers, whether this layer opens it and its nesting level (one for an outermost group).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroupAlpha {
    pub alpha: f32,
    pub bounds: ScissorRect,
    pub begin: bool,
    pub depth: u8,
    pub scope: Option<CompositeScope>,
}

impl GroupAlpha {
    pub fn continued(self) -> Self {
        Self { begin: false, ..self }
    }
}

/// 🔖️ Proof that [`DrawList::begin_group_alpha`] opened a group; closing a refused one does nothing.
#[derive(Clone, Copy, Debug)]
pub struct GroupAlphaMark(bool);

impl DrawList {
    /// 🫥️ The innermost open group, the one every new layer joins.
    pub(super) fn active_group(&self) -> Option<GroupAlpha> {
        self.group_stack.iter().rev().flatten().next().copied()
    }

    /// 🫥️ Opens a group over `bounds` (clipped to the active scissor and the enclosing group) painted at `alpha`. Groups nest up to [`GROUP_ALPHA_DEPTH`] levels, and an alpha of one or more is no group.
    pub fn begin_group_alpha(&mut self, bounds: semio_ui_theme::geometry::Rect, alpha: f32) -> GroupAlphaMark {
        let parent = self.active_group();
        let level = self.group_stack.iter().flatten().count();
        if level >= GROUP_ALPHA_DEPTH || !alpha.is_finite() || alpha >= 1.0 || !self.claim_retained_output(1, size_of::<DrawLayer>()) {
            return GroupAlphaMark(false);
        }
        let mut clip = ScissorRect::from_rect(bounds, self.screen_h);
        if let Some(scissor) = self.scissor_stack.last() {
            clip = scissor.intersect(&clip);
        }
        if let Some(parent) = parent {
            clip = parent.bounds.intersect(&clip);
        }
        self.open_group(level, GroupAlpha { alpha: alpha.max(0.0), bounds: clip, begin: false, depth: level as u8 + 1, scope: None })
    }

    fn open_group(&mut self, level: usize, group: GroupAlpha) -> GroupAlphaMark {
        self.group_stack[level] = Some(group);
        self.layers.push(DrawLayer { scissor: self.scissor_stack.last().copied(), clip: self.clip_stack.last().cloned(), foreground_of: self.active_foreground_of(), group: Some(GroupAlpha { begin: true, ..group }), space: self.paint_space(), ..DrawLayer::default() });
        GroupAlphaMark(true)
    }

    /// 🖼️ Opens a compositing scope with its own texture over `scope.region`, composited inside `bounds` at `alpha`. Until [`DrawList::end_scope`] the enclosing scissors do not clip, so paint outside the visible rectangle still feeds a blur or a shadow.
    pub fn begin_scope(&mut self, bounds: semio_ui_theme::geometry::Rect, alpha: f32, scope: CompositeScope) -> ScopeMark {
        let level = self.group_stack.iter().flatten().count();
        if level >= GROUP_ALPHA_DEPTH || !alpha.is_finite() || !scope.region.iter().all(|value| value.is_finite()) || !self.claim_retained_output(1, size_of::<DrawLayer>()) {
            return ScopeMark { mark: GroupAlphaMark(false), scissors: Vec::new() };
        }
        let group = GroupAlpha { alpha: alpha.clamp(0.0, 1.0), bounds: ScissorRect::from_rect(bounds, self.screen_h), begin: false, depth: level as u8 + 1, scope: Some(scope) };
        let scissors = std::mem::take(&mut self.scissor_stack);
        let mark = self.open_group(level, group);
        ScopeMark { mark, scissors }
    }

    /// 🖼️ Closes the scope `mark` opened and restores the scissors it took.
    pub fn end_scope(&mut self, mark: ScopeMark) {
        if mark.mark.0 {
            self.scissor_stack = mark.scissors;
            self.end_group_alpha(mark.mark);
        }
    }

    /// 🫥️ Closes the innermost group `mark` opened: later paint lands in a layer outside it, back in the enclosing group when there is one.
    pub fn end_group_alpha(&mut self, mark: GroupAlphaMark) {
        let Some(level) = self.group_stack.iter().rposition(Option::is_some).filter(|_| mark.0) else { return };
        self.group_stack[level] = None;
        if !self.claim_retained_output(1, size_of::<DrawLayer>()) {
            return;
        }
        self.layers.push(DrawLayer { scissor: self.scissor_stack.last().copied(), clip: self.clip_stack.last().cloned(), foreground_of: self.active_foreground_of(), group: self.active_group().map(GroupAlpha::continued), space: self.paint_space(), ..DrawLayer::default() });
    }
}
