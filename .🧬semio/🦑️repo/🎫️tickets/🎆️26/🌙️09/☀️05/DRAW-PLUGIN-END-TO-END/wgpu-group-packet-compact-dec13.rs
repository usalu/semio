//! 🧮 Bounded group measurement over the staged layer wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect { pub x: u32, pub y: u32, pub w: u32, pub h: u32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Space { CanvasSrgb, LinearAttachment }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Group { pub identity: u64, pub depth: u8, pub begin: bool, pub bounds: Rect, pub blend: u32, pub space: Space, pub isolated: bool, pub alpha_bits: u32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grant { pub bytes: u64, pub copy_bytes: u64, pub targets: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config { pub width: u32, pub height: u32, pub max_dimension: u32, pub pixel_bytes: u64, pub target_header: u64, pub scratch_header: u64, pub uniform_bytes: u64, pub uniform_header: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Demand { pub peak_depth: u64, pub target_bytes: u64, pub scratch_bytes: u64, pub uniform_bytes: u64, pub header_bytes: u64, pub total_bytes: u64, pub copies: u64, pub copy_bytes: u64, pub scratch_extent: Option<(u32, u32)> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal { InvalidExtent, Malformed, Overflow, Grant }
/// ✂️ Resolve a physical crop against the attachment.
pub fn clip(r: Rect, width: u32, height: u32) -> Option<Rect> {
    let x = r.x.min(width); let y = r.y.min(height);
    let w = r.x.saturating_add(r.w).min(width).checked_sub(x)?;
    let h = r.y.saturating_add(r.h).min(height).checked_sub(y)?;
    (w > 0 && h > 0).then_some(Rect { x, y, w, h })
}
fn same(a: Group, b: Group) -> bool { Group { begin: false, ..a } == Group { begin: false, ..b } }
/// 🧭 Stores only immutable begin-layer indices, resolving metadata on demand.
pub struct Cursor { config: Config, scale: f32, stack: [u32; 255], depth: usize, peak: u64, copies: u64, copy_bytes: u64, scratch_width: u32, scratch_height: u32, overlay: bool }
fn physical(r: Rect, scale: f32) -> Rect {
    if r.w == 0 || r.h == 0 { return Rect { x: 0, y: 0, w: 0, h: 0 }; }
    Rect { x: (r.x as f32 * scale) as u32, y: (r.y as f32 * scale) as u32, w: ((r.w as f32 * scale).round() as u32).max(1), h: ((r.h as f32 * scale).round() as u32).max(1) }
}
impl Cursor {
    pub fn new(config: Config, scale: f32) -> Result<Self, Refusal> {
        if config.width == 0 || config.height == 0 || config.width > config.max_dimension || config.height > config.max_dimension || config.pixel_bytes == 0 || !scale.is_finite() || scale <= 0.0 { return Err(Refusal::InvalidExtent); }
        u64::from(config.width).checked_mul(u64::from(config.height)).and_then(|v| v.checked_mul(config.pixel_bytes)).ok_or(Refusal::Overflow)?;
        Ok(Self { config, scale, stack: [0; 255], depth: 0, peak: 0, copies: 0, copy_bytes: 0, scratch_width: 0, scratch_height: 0, overlay: false })
    }
    pub fn ingest(&mut self, index: usize, group: Option<Group>, mut lookup: impl FnMut(u32) -> Option<Group>) -> Result<(), Refusal> {
        let next = group.map_or(0, |g| usize::from(g.depth));
        if group.is_some_and(|g| g.depth == 0 || g.blend > 15 || !f32::from_bits(g.alpha_bits).is_finite() || !(0.0..=1.0).contains(&f32::from_bits(g.alpha_bits))) { return Err(Refusal::Malformed); }
        if let Some(_g) = group.filter(|g| g.begin) {
            if next != self.depth + 1 || next > self.stack.len() { return Err(Refusal::Malformed); }
            self.stack[self.depth] = u32::try_from(index).map_err(|_| Refusal::Overflow)?;
            self.depth = next; self.peak = self.peak.max(next as u64); return Ok(());
        }
        if next == self.depth {
            if let Some(g) = group { if !same(lookup(self.stack[self.depth - 1]).ok_or(Refusal::Malformed)?, g) { return Err(Refusal::Malformed); } }
            return Ok(());
        }
        if self.depth == 0 || next + 1 != self.depth { return Err(Refusal::Malformed); }
        if let Some(g) = group { if !same(lookup(self.stack[next - 1]).ok_or(Refusal::Malformed)?, g) { return Err(Refusal::Malformed); } }
        let closed = lookup(self.stack[self.depth - 1]).ok_or(Refusal::Malformed)?;
        if closed.space == Space::CanvasSrgb {
            if let Some(r) = clip(physical(closed.bounds, self.scale), self.config.width, self.config.height) {
                let bytes = u64::from(r.w).checked_mul(u64::from(r.h)).and_then(|v| v.checked_mul(self.config.pixel_bytes)).ok_or(Refusal::Overflow)?;
                let copies = self.copies.checked_add(1).ok_or(Refusal::Overflow)?;
                let copy_bytes = self.copy_bytes.checked_add(bytes).ok_or(Refusal::Overflow)?;
                self.copies = copies; self.copy_bytes = copy_bytes; self.scratch_width = self.scratch_width.max(r.w); self.scratch_height = self.scratch_height.max(r.h);
            }
        }
        self.depth = next; Ok(())
    }
    /// 🧱 Requires a closed render stream before overlay ingestion.
    pub fn begin_overlay(&mut self) -> Result<(), Refusal> { if self.overlay || self.depth != 0 { return Err(Refusal::Malformed); } self.overlay = true; Ok(()) }
    /// 🎟️ Admit the complete summary against the attachment grant.
    pub fn finish(self, grant: Grant) -> Result<Demand, Refusal> {
        if self.depth != 0 { return Err(Refusal::Malformed); }
        let surface = u64::from(self.config.width).checked_mul(u64::from(self.config.height)).and_then(|v| v.checked_mul(self.config.pixel_bytes)).ok_or(Refusal::Overflow)?;
        let target_bytes = surface.checked_mul(self.peak).ok_or(Refusal::Overflow)?;
        let scratch_bytes = u64::from(self.scratch_width).checked_mul(u64::from(self.scratch_height)).and_then(|v| v.checked_mul(self.config.pixel_bytes)).ok_or(Refusal::Overflow)?;
        let uniform_bytes = if self.copies > 0 { self.config.uniform_bytes } else { 0 };
        let header_bytes = self.config.target_header.checked_mul(self.peak).and_then(|v| if self.copies > 0 { v.checked_add(self.config.scratch_header)?.checked_add(self.config.uniform_header) } else { Some(v) }).ok_or(Refusal::Overflow)?;
        let total_bytes = target_bytes.checked_add(scratch_bytes).and_then(|v| v.checked_add(uniform_bytes)).and_then(|v| v.checked_add(header_bytes)).ok_or(Refusal::Overflow)?;
        if total_bytes > grant.bytes || self.copy_bytes > grant.copy_bytes || self.peak > grant.targets { return Err(Refusal::Grant); }
        Ok(Demand { peak_depth: self.peak, target_bytes, scratch_bytes, uniform_bytes, header_bytes, total_bytes, copies: self.copies, copy_bytes: self.copy_bytes, scratch_extent: (self.copies > 0).then_some((self.scratch_width, self.scratch_height)) })
    }
}
/// 🔌 Physical cut for the incremental prepared-packet layer hook.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhysicalCut { pub config: Config, pub scale: f32, pub grant: Grant }
/// 📦 A missing physical cut refuses explicit Canvas groups.
pub struct PacketGroups { cursor: Option<Cursor>, cut: Option<PhysicalCut>, overlay: bool }
impl PacketGroups {
    pub fn new(cut: Option<PhysicalCut>) -> Result<Self, Refusal> {
        Ok(Self { cursor: cut.map(|c| Cursor::new(c.config,c.scale)).transpose()?, cut, overlay: false })
    }
    pub fn layer(&mut self, index: usize, group: Option<Group>, lookup: impl FnMut(u32) -> Option<Group>) -> Result<(), Refusal> {
        let Some(cursor) = self.cursor.as_mut() else { return if group.is_some_and(|g| g.space == Space::CanvasSrgb) { Err(Refusal::Grant) } else { Ok(()) } };
        cursor.ingest(index,group,lookup)
    }
    pub fn begin_overlay(&mut self) -> Result<(), Refusal> {
        if self.overlay { return Err(Refusal::Malformed); }
        if let Some(cursor) = self.cursor.as_mut() { cursor.begin_overlay()?; }
        self.overlay = true; Ok(())
    }
    pub fn finish(self) -> Result<Option<Demand>, Refusal> {
        match (self.cursor,self.cut) { (Some(c),Some(cut)) => c.finish(cut.grant).map(Some), (None,None) => Ok(None), _ => Err(Refusal::Malformed) }
    }
}
