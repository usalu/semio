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
s=group.read_text()
s=s.replace("pub const GROUP_ALPHA_DEPTH: usize = 4;", "pub const GROUP_ALPHA_DEPTH: usize = u8::MAX as usize;")
s=s.replace("#[derive(Clone, Copy, Debug, PartialEq)]\npub struct GroupAlpha {", """/// 🎨 Blend operation applied against the actual parent backdrop.
#[repr(u32)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GroupBlendMode {
    #[default]
    Normal = 0, Multiply = 1, Screen = 2, Overlay = 3, Darken = 4, Lighten = 5,
    ColorDodge = 6, ColorBurn = 7, HardLight = 8, SoftLight = 9, Difference = 10,
    Exclusion = 11, Hue = 12, Saturation = 13, Color = 14, Luminosity = 15,
}

/// ❌ Explicit group metadata or admission was invalid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupError { InvalidOpacity, InvalidBounds, Depth, Allocation, Capacity, MismatchedEnd }

/// 🎟️ Identifies the exact scope to close.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroupMark { identity: u64, depth: u8 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroupAlpha {
    pub identity: u64,
    pub isolated: bool,
    pub blend: GroupBlendMode,""")
s=s.replace("let group = GroupAlpha { alpha: alpha.max(0.0), bounds: clip, begin: false, depth: level as u8 + 1 };", "let group = GroupAlpha { identity: 0, isolated: true, blend: GroupBlendMode::Normal, alpha: alpha.max(0.0), bounds: clip, begin: false, depth: level as u8 + 1 };")
# Vec stack also preserves legacy refusal contract.
s=s.replace("self.group_stack[level] = Some(group);", "if self.group_stack.try_reserve(1).is_err() { return GroupAlphaMark(false); }\n        self.group_stack.push(Some(group));")
s=s.replace("self.group_stack[level] = None;", "self.group_stack.remove(level);")
insert="""
    /// 🫥️ Opens an explicit isolated scope; failures require discarding the candidate.
    pub fn begin_group(&mut self, bounds: semio_ui_theme::geometry::Rect, alpha: f32, blend: GroupBlendMode, isolated: bool, identity: u64) -> Result<GroupMark, GroupError> {
        if !alpha.is_finite() || !(0.0..=1.0).contains(&alpha) { return Err(GroupError::InvalidOpacity); }
        if ![bounds.x, bounds.y, bounds.w, bounds.h, bounds.x + bounds.w, bounds.y + bounds.h].iter().all(|v| v.is_finite()) || bounds.w < 0.0 || bounds.h < 0.0 { return Err(GroupError::InvalidBounds); }
        let level = self.group_stack.len();
        if level >= GROUP_ALPHA_DEPTH { return Err(GroupError::Depth); }
        self.group_stack.try_reserve(1).map_err(|_| GroupError::Allocation)?;
        if !self.claim_retained_output(1, size_of::<DrawLayer>()) { return Err(GroupError::Capacity); }
        let mut clip = ScissorRect::from_rect(bounds, self.screen_h);
        if let Some(scissor) = self.scissor_stack.last() { clip = scissor.intersect(&clip); }
        if let Some(parent) = self.active_group() { clip = parent.bounds.intersect(&clip); }
        let group = GroupAlpha { identity, isolated, blend, alpha, bounds: clip, begin: false, depth: level as u8 + 1 };
        let layer = DrawLayer { scissor: self.scissor_stack.last().copied(), clip: self.clip_stack.last().cloned(), foreground_of: self.active_foreground_of(), group: Some(GroupAlpha { begin: true, ..group }), ..DrawLayer::default() };
        self.layers.try_push(layer).map_err(|_| GroupError::Allocation)?;
        self.group_stack.push(Some(group));
        Ok(GroupMark { identity, depth: group.depth })
    }

    /// 🫥️ Closes the exact innermost scope; failures require discarding the candidate.
    pub fn end_group(&mut self, mark: GroupMark) -> Result<(), GroupError> {
        let group = self.active_group().ok_or(GroupError::MismatchedEnd)?;
        if group.identity != mark.identity || group.depth != mark.depth { return Err(GroupError::MismatchedEnd); }
        if !self.claim_retained_output(1, size_of::<DrawLayer>()) { return Err(GroupError::Capacity); }
        let parent = self.group_stack.iter().rev().skip(1).flatten().next().copied().map(GroupAlpha::continued);
        let layer = DrawLayer { scissor: self.scissor_stack.last().copied(), clip: self.clip_stack.last().cloned(), foreground_of: self.active_foreground_of(), group: parent, ..DrawLayer::default() };
        self.layers.try_push(layer).map_err(|_| GroupError::Allocation)?;
        self.group_stack.pop();
        Ok(())
    }
"""
s=s.replace("    /// 🫥️ Closes the innermost group `mark` opened",insert+"\n    /// 🫥️ Closes the innermost group `mark` opened")
changes[group]=s
types=base/"🦀️.rs"
edit(types,"pub use group_alpha::{GroupAlpha, GroupAlphaMark, GROUP_ALPHA_DEPTH};","pub use group_alpha::{GroupAlpha, GroupAlphaMark, GroupBlendMode, GroupError, GroupMark, GROUP_ALPHA_DEPTH};")
lst=base/"📋️draw-list-and-retained-output/🦀️.rs"
edit(lst,"group_stack: [Option<GroupAlpha>; GROUP_ALPHA_DEPTH]","group_stack: Vec<Option<GroupAlpha>>")
edit(lst,"group_stack: self.group_stack, retained_output:","group_stack: self.group_stack.clone(), retained_output:")
s=changes[lst].replace("group_stack: [None; GROUP_ALPHA_DEPTH]","group_stack: Vec::new()")
changes[lst]=s
queries=base/"🖊️draw-list-queries-and-push/🦀️.rs"
edit(queries,"self.group_stack = [None; GROUP_ALPHA_DEPTH];","self.group_stack.clear();")
append=base/"📥️retained-append/🦀️.rs"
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
    for id in 0..GROUP_ALPHA_DEPTH {
        marks.push(draw.begin_group(rect, 1.0, GroupBlendMode::Normal, true, id as u64).unwrap());
    }
    assert_eq!(draw.begin_group(rect, 1.0, GroupBlendMode::Normal, true, 999), Err(GroupError::Depth));
    while let Some(mark) = marks.pop() { draw.end_group(mark).unwrap(); }
    assert!(draw.layers.last().unwrap().group.is_none());
}
"""
changes[tests]=s
out=ticket/"🗑️generated"
out.mkdir(exist_ok=True)
with zipfile.ZipFile(out/"wgpu-group-blend-packet-dec13.zip","w",zipfile.ZIP_DEFLATED) as z:
 for path, content in changes.items(): z.writestr(str(path),content)
patch="".join("".join(difflib.unified_diff(p.read_text().splitlines(True),s.splitlines(True),fromfile="a/"+str(p),tofile="b/"+str(p))) for p,s in changes.items())
(ticket/"wgpu-group-blend-packet-dec13.DRAFT.patch").write_text(patch)
print("staged",len(changes),"files")
