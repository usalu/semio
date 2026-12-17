from pathlib import Path
import difflib, zipfile
root=Path(".")
ticket=root/".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
base=Path("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🏷️types")
changes={}
def edit(path, old, new):
 s=changes.get(path, path.read_text())
 assert old in s, (str(path),old)
 changes[path]=s.replace(old,new,1)
group=base/"🫥️group-alpha/🦀️.rs"
s='//! 🫥️ Isolated group packet boundaries and admitted group scopes.\nuse super::*;\n\n/// 🪜️ Legacy opacity groups preserve their existing nesting limit.\npub const GROUP_ALPHA_DEPTH: usize = 4;\n/// 🪜️ Explicit group depth is bounded by the packet cursor.\npub const GROUP_DEPTH: usize = u8::MAX as usize;\n\n/// 🎨 Blend operation applied against the actual parent backdrop.\n#[repr(u32)]\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub enum GroupBlendMode {\n    #[default]\n    Normal = 0, Multiply = 1, Screen = 2, Overlay = 3, Darken = 4, Lighten = 5,\n    ColorDodge = 6, ColorBurn = 7, HardLight = 8, SoftLight = 9, Difference = 10,\n    Exclusion = 11, Hue = 12, Saturation = 13, Color = 14, Luminosity = 15,\n}\n\n/// ❌ Explicit group metadata or admission was invalid.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum GroupError { InvalidOpacity, InvalidBounds, Depth, Allocation, Capacity, MismatchedEnd }\n\n/// 🫥️ The innermost group carried by a draw layer.\n#[derive(Clone, Copy, Debug, PartialEq)]\npub struct GroupAlpha {\n    pub identity: u64,\n    pub isolated: bool,\n    pub blend: GroupBlendMode,\n    pub alpha: f32,\n    pub bounds: ScissorRect,\n    pub begin: bool,\n    pub depth: u8,\n}\n\nimpl GroupAlpha {\n    pub fn continued(self) -> Self { Self { begin: false, ..self } }\n}\n\n/// 🎟️ Scope generation and its previous inline state.\n#[derive(Clone, Copy, Debug, PartialEq)]\npub struct GroupMark {\n    generation: u64,\n    parent_generation: u64,\n    parent: Option<GroupAlpha>,\n}\n\n/// 🔖️ Proof of a legacy opacity group opening.\n#[derive(Clone, Copy, Debug)]\npub struct GroupAlphaMark(Option<GroupMark>);\n\nimpl DrawList {\n    /// 🫥️ The innermost open group.\n    pub(super) fn active_group(&self) -> Option<GroupAlpha> { self.group_active }\n\n    fn open_group(&mut self, bounds: semio_ui_theme::geometry::Rect, alpha: f32, blend: GroupBlendMode, isolated: bool, identity: u64, limit: usize) -> Result<GroupMark, GroupError> {\n        let parent = self.group_active;\n        let level = parent.map_or(0, |group| group.depth as usize);\n        if level >= limit { return Err(GroupError::Depth); }\n        let generation = self.group_sequence.checked_add(1).ok_or(GroupError::Capacity)?;\n        if !self.claim_retained_output(1, size_of::<DrawLayer>()) { return Err(GroupError::Capacity); }\n        let mut clip = ScissorRect::from_rect(bounds, self.screen_h);\n        if let Some(scissor) = self.scissor_stack.last() { clip = scissor.intersect(&clip); }\n        if let Some(parent) = parent { clip = parent.bounds.intersect(&clip); }\n        let group = GroupAlpha { identity, isolated, blend, alpha, bounds: clip, begin: false, depth: level as u8 + 1 };\n        let layer = DrawLayer { scissor: self.scissor_stack.last().copied(), clip: self.clip_stack.last().cloned(), foreground_of: self.active_foreground_of(), group: Some(GroupAlpha { begin: true, ..group }), ..DrawLayer::default() };\n        self.layers.try_push(layer).map_err(|_| GroupError::Allocation)?;\n        let mark = GroupMark { generation, parent_generation: self.group_active_generation, parent };\n        self.group_sequence = generation;\n        self.group_active_generation = generation;\n        self.group_active = Some(group);\n        Ok(mark)\n    }\n\n    /// 🫥️ Opens an explicit scope; discard the candidate on error.\n    pub fn begin_group(&mut self, bounds: semio_ui_theme::geometry::Rect, alpha: f32, blend: GroupBlendMode, isolated: bool, identity: u64) -> Result<GroupMark, GroupError> {\n        if !alpha.is_finite() || !(0.0..=1.0).contains(&alpha) { return Err(GroupError::InvalidOpacity); }\n        if ![bounds.x, bounds.y, bounds.w, bounds.h, bounds.x + bounds.w, bounds.y + bounds.h].iter().all(|v| v.is_finite()) || bounds.w < 0.0 || bounds.h < 0.0 { return Err(GroupError::InvalidBounds); }\n        self.open_group(bounds, alpha, blend, isolated, identity, GROUP_DEPTH)\n    }\n\n    /// 🫥️ Closes the exact innermost scope; discard the candidate on error.\n    pub fn end_group(&mut self, mark: GroupMark) -> Result<(), GroupError> {\n        if self.group_active.is_none() || self.group_active_generation != mark.generation { return Err(GroupError::MismatchedEnd); }\n        if !self.claim_retained_output(1, size_of::<DrawLayer>()) { return Err(GroupError::Capacity); }\n        let layer = DrawLayer { scissor: self.scissor_stack.last().copied(), clip: self.clip_stack.last().cloned(), foreground_of: self.active_foreground_of(), group: mark.parent.map(GroupAlpha::continued), ..DrawLayer::default() };\n        self.layers.try_push(layer).map_err(|_| GroupError::Allocation)?;\n        self.group_active = mark.parent;\n        self.group_active_generation = mark.parent_generation;\n        Ok(())\n    }\n\n    /// 🫥️ Opens a legacy opacity group when its original limits permit it.\n    pub fn begin_group_alpha(&mut self, bounds: semio_ui_theme::geometry::Rect, alpha: f32) -> GroupAlphaMark {\n        if !alpha.is_finite() || alpha >= 1.0 { return GroupAlphaMark(None); }\n        GroupAlphaMark(self.open_group(bounds, alpha.max(0.0), GroupBlendMode::Normal, true, 0, GROUP_ALPHA_DEPTH).ok())\n    }\n\n    /// 🫥️ Closes a legacy opacity group if its mark is current.\n    pub fn end_group_alpha(&mut self, mark: GroupAlphaMark) {\n        if let Some(mark) = mark.0 { let _ = self.end_group(mark); }\n    }\n}\n'
s=s.replace("/// ❌ Explicit group metadata or admission was invalid.", """/// 🌈 Compositing coordinates and attachment policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupCompositeSpace { CanvasSrgb, LinearAttachment }

/// ❌ Explicit group metadata or admission was invalid.""")
s=s.replace("    pub blend: GroupBlendMode,\n", "    pub blend: GroupBlendMode,\n    pub composite_space: GroupCompositeSpace,\n")
s=s.replace("identity: u64, limit: usize) -> Result<GroupMark, GroupError>", "identity: u64, composite_space: GroupCompositeSpace, limit: usize) -> Result<GroupMark, GroupError>")
s=s.replace("let group = GroupAlpha { identity, isolated, blend, alpha,", "let group = GroupAlpha { identity, isolated, blend, composite_space, alpha,")
s=s.replace("blend, isolated, identity, GROUP_DEPTH)", "blend, isolated, identity, GroupCompositeSpace::CanvasSrgb, GROUP_DEPTH)")
s=s.replace("GroupBlendMode::Normal, true, 0, GROUP_ALPHA_DEPTH)", "GroupBlendMode::Normal, true, 0, GroupCompositeSpace::LinearAttachment, GROUP_ALPHA_DEPTH)")
changes[group]=s
types=base/"🦀️.rs"
edit(types,"pub use group_alpha::{GroupAlpha, GroupAlphaMark, GROUP_ALPHA_DEPTH};","pub use group_alpha::{GroupAlpha, GroupAlphaMark, GroupBlendMode, GroupCompositeSpace, GroupError, GroupMark, GROUP_ALPHA_DEPTH, GROUP_DEPTH};")
lst=base/"📋️draw-list-and-retained-output/🦀️.rs"
edit(lst,"group_stack: [Option<GroupAlpha>; GROUP_ALPHA_DEPTH]","group_active: Option<GroupAlpha>,\n    pub(super) group_active_generation: u64,\n    pub(super) group_sequence: u64")
edit(lst,"group_stack: self.group_stack, retained_output:","group_active: self.group_active, group_active_generation: self.group_active_generation, group_sequence: self.group_sequence, retained_output:")
changes[lst]=changes[lst].replace("group_stack: [None; GROUP_ALPHA_DEPTH]", "group_active: None, group_active_generation: 0, group_sequence: 0")
queries=base/"🖊️draw-list-queries-and-push/🦀️.rs"
edit(queries,"self.group_stack = [None; GROUP_ALPHA_DEPTH];","self.group_active = None; self.group_active_generation = 0;")
append=base/"📥️retained-append/🦀️.rs"
edit(append,"if !candidate.scissor_stack.is_empty()", "if candidate.group_active.is_some() || !candidate.scissor_stack.is_empty()")
edit(append,"let source = std::mem::replace(candidate, DrawList::empty());", """let mut empty = DrawList::empty();
        empty.group_sequence = candidate.group_sequence;
        let source = std::mem::replace(candidate, empty);""")

edit(append,"let mut layer = work.source.layers.pop().ok_or(RetainedOutputError::Capacity)?;", """if let (Some(parent), Some(group)) = (self.active_group(), work.source.layers.last().and_then(|layer| layer.group)) {
                        group.depth.checked_add(parent.depth).ok_or(RetainedOutputError::Capacity)?;
                    }
                    let mut layer = work.source.layers.pop().ok_or(RetainedOutputError::Capacity)?;""")
edit(append,"if let Some(group) = self.active_group() { layer.group = Some(group); }", """if let Some(parent) = self.active_group() {
                        layer.group = match layer.group {
                            Some(mut group) => {
                                group.depth = group.depth.checked_add(parent.depth).ok_or(RetainedOutputError::Capacity)?;
                                group.bounds = group.bounds.intersect(&parent.bounds);
                                Some(group)
                            }
                            None => Some(parent.continued()),
                        };
                    }""")
tests=base/"🫥️group-alpha/🧪️tests/🔬️unit/🦀️.rs"
s=tests.read_text()
s += """
#[test]
fn explicit_groups_keep_identity_blend_and_nested_boundaries() {
    let mut draw = DrawList::default();
    let rect = Rect::new(0.0, 0.0, 8.0, 8.0);
    let outer = draw.begin_group(rect, 1.0, GroupBlendMode::Multiply, true, 11).unwrap();
    let inner = draw.begin_group(rect, 0.5, GroupBlendMode::Screen, true, 12).unwrap();
    assert_eq!(draw.end_group(outer), Err(GroupError::MismatchedEnd));
    draw.end_group(inner).unwrap();
    draw.end_group(outer).unwrap();
    let groups: Vec<_> = draw.layers.iter().map(|layer| layer.group).collect();
    assert_eq!(groups[1].unwrap().identity, 11);
    assert_eq!(groups[1].unwrap().blend as u32, 1);
    assert_eq!(groups[2].unwrap().blend as u32, 2);
    assert_eq!(groups[3].unwrap().identity, 11);
    assert!(groups[4].is_none());
}

#[test]
fn explicit_group_invalid_input_and_depth_are_reported() {
    let mut draw = DrawList::default();
    let rect = Rect::new(0.0, 0.0, 8.0, 8.0);
    assert_eq!(draw.begin_group(rect, f32::NAN, GroupBlendMode::Normal, true, 1), Err(GroupError::InvalidOpacity));
    let mut marks = Vec::new();
    for id in 0..GROUP_DEPTH {
        marks.push(draw.begin_group(rect, 1.0, GroupBlendMode::Normal, true, id as u64).unwrap());
    }
    assert_eq!(draw.begin_group(rect, 1.0, GroupBlendMode::Normal, true, 999), Err(GroupError::Depth));
    while let Some(mark) = marks.pop() { draw.end_group(mark).unwrap(); }
    assert!(draw.layers.last().unwrap().group.is_none());
}
"""
s += """
#[test]
fn retained_append_refuses_unclosed_group_without_consuming_candidate() {
    let mut target = DrawList::default();
    let mut candidate = DrawList::default();
    let mark = candidate.begin_group(Rect::new(0.0, 0.0, 4.0, 4.0), 1.0, GroupBlendMode::Normal, true, 1).unwrap();
    assert!(matches!(target.begin_retained_append(&mut candidate).0, Err(RetainedOutputError::Capacity)));
    assert!(candidate.active_group().is_some());
    candidate.end_group(mark).unwrap();
}
"""
changes[tests]=s
out=ticket/"🗑️generated"
out.mkdir(exist_ok=True)
with zipfile.ZipFile(out/"wgpu-group-blend-packet-inline-dec13.zip","w",zipfile.ZIP_DEFLATED) as z:
 for path, content in changes.items(): z.writestr(str(path),content)
patch="".join("".join(difflib.unified_diff(p.read_text().splitlines(True),s.splitlines(True),fromfile="a/"+str(p),tofile="b/"+str(p))) for p,s in changes.items())
(ticket/"wgpu-group-blend-packet-inline-dec13.DRAFT.patch").write_text(patch)
print("staged",len(changes),"files")
