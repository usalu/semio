//! 🗺️ The planning of compositing scope textures without a GPU: where a scope's texture lies, how fine it is under the memory budget and which pooled texture serves it. See [`super`].

/// 🧮️ The most bytes the pooled scope textures of one surface hold.
pub const SCOPE_BUDGET_BYTES: u64 = 256 << 20;

/// 📐️ Texture sides are rounded up to this step, so a panned or grown scope keeps its pooled texture.
pub const SCOPE_TEXTURE_STEP: u32 = 64;

const SURFACE_BYTES: u64 = 8;
const WORK_BYTES: u64 = 4;
const EFFECT_WORKS: u64 = 3;

/// 🧱️ A colour and depth pair a scope paints into, or one colour texture a filter or backdrop copy uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeTextureKind {
    Surface,
    Work,
}

impl ScopeTextureKind {
    /// 🧮️ The bytes one pixel of this texture kind costs.
    pub const fn bytes_per_pixel(self) -> u64 {
        match self {
            Self::Surface => SURFACE_BYTES,
            Self::Work => WORK_BYTES,
        }
    }
}

/// 📍️ A target in physical surface pixels: its top left corner, its size and how many target pixels one surface pixel takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScopeFrame {
    pub origin: [f32; 2],
    pub size: [u32; 2],
    pub scale: f32,
}

/// 📏️ The frame a logical rectangle takes on a surface of scale factor `dpr`, at full resolution and at least one pixel. `snapped` keeps its corner on the surface's pixel grid; a cached picture keeps the exact corner, so it does not change while the view moves.
pub fn scope_frame(region: [f32; 4], dpr: f32, snapped: bool) -> ScopeFrame {
    let [x, y, width, height] = region;
    if !snapped {
        return ScopeFrame { origin: [x * dpr, y * dpr], size: [((width * dpr).ceil() as u32).max(1), ((height * dpr).ceil() as u32).max(1)], scale: 1.0 };
    }
    let left = (x * dpr).floor();
    let top = (y * dpr).floor();
    let right = ((x + width) * dpr).ceil();
    let bottom = ((y + height) * dpr).ceil();
    ScopeFrame { origin: [left, top], size: [((right - left) as u32).max(1), ((bottom - top) as u32).max(1)], scale: 1.0 }
}

/// 🗃️ What a frame does with the filtered picture it remembers for a scope's content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopePictureUse {
    Reuse,
    Stretch,
    Filter,
}

/// 🧭️ Reuses a picture filtered at the wanted resolution, stretches one of another resolution while a zoom settles and filters again otherwise.
pub fn scope_picture_use(remembered: Option<u64>, wanted: u64, settling: bool) -> ScopePictureUse {
    match remembered {
        Some(stamp) if stamp == wanted => ScopePictureUse::Reuse,
        Some(_) if settling => ScopePictureUse::Stretch,
        _ => ScopePictureUse::Filter,
    }
}

/// 🔎️ How far a filter pass of standard deviation `sigma` target pixels shrinks its picture, a power of two, so the kernel stays short; a running gesture shrinks further.
pub fn scope_filter_factor(sigma: f32, interactive: bool) -> u32 {
    let limit = if interactive { 3.0 } else { 8.0 };
    let mut factor = 1_u32;
    while sigma / factor as f32 > limit && factor < 64 {
        factor *= 2;
    }
    if interactive && sigma > 2.0 {
        factor.max(2)
    } else {
        factor
    }
}

/// 📐️ The admitted size of one scope: the fraction of full resolution it renders at, its texture and the bytes it holds for its filters and backdrop copy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScopeSize {
    pub scale: f32,
    pub texture: [u32; 2],
    pub reserved: u64,
}

#[derive(Clone, Copy, Debug)]
struct Slot {
    kind: ScopeTextureKind,
    size: [u32; 2],
    busy: bool,
    frame: u64,
    key: Option<u64>,
}

impl Slot {
    fn bytes(&self) -> u64 {
        u64::from(self.size[0]) * u64::from(self.size[1]) * self.kind.bytes_per_pixel()
    }
}

/// 🪣️ The bounded pool of scope textures, by slot index: the owner of the textures creates one for every fresh slot and drops one for every evicted slot.
#[derive(Debug)]
pub struct ScopePool {
    budget: u64,
    max_side: u32,
    slots: Vec<Option<Slot>>,
    reserved: u64,
    frame: u64,
    evicted: Vec<usize>,
}

fn rounded(side: u32, limit: u32) -> u32 {
    side.max(1).div_ceil(SCOPE_TEXTURE_STEP).saturating_mul(SCOPE_TEXTURE_STEP).min(limit.max(1))
}

impl ScopePool {
    /// 🆕️ An empty pool of at most `budget` bytes whose textures have no side above `max_side`.
    pub fn new(budget: u64, max_side: u32) -> Self {
        Self { budget, max_side: max_side.max(1), slots: Vec::new(), reserved: 0, frame: 1, evicted: Vec::new() }
    }

    /// 🧮️ The bytes of every pooled texture.
    pub fn allocated_bytes(&self) -> u64 {
        self.slots.iter().flatten().map(Slot::bytes).sum()
    }

    fn busy_bytes(&self) -> u64 {
        self.slots.iter().flatten().filter(|slot| slot.busy).map(Slot::bytes).sum()
    }

    /// 🎟️ Sizes a scope of `full` pixels whose backdrop copy has `backdrop` pixels: full resolution when it fits what is left of the budget, else half of it again until it does. `None` when not even one texture step fits, and the scope then paints into its parent.
    pub fn admit(&mut self, full: [u32; 2], backdrop: [u32; 2], effect: bool) -> Option<ScopeSize> {
        let left = self.budget.saturating_sub(self.busy_bytes()).saturating_sub(self.reserved);
        let copy = u64::from(rounded(backdrop[0], self.max_side)) * u64::from(rounded(backdrop[1], self.max_side)) * WORK_BYTES;
        let works = if effect { EFFECT_WORKS * WORK_BYTES } else { 0 };
        let mut scale = 1.0_f32;
        loop {
            let side = |full: u32| ((full as f32 * scale).ceil() as u32).max(1);
            let wanted = [side(full[0]), side(full[1])];
            let texture = [rounded(wanted[0], self.max_side), rounded(wanted[1], self.max_side)];
            let area = u64::from(texture[0]) * u64::from(texture[1]);
            let reserved = area * works + copy;
            if wanted[0] <= self.max_side && wanted[1] <= self.max_side && area * SURFACE_BYTES + reserved <= left {
                self.reserved += reserved;
                return Some(ScopeSize { scale, texture, reserved });
            }
            if wanted == [1, 1] {
                return None;
            }
            scale *= 0.5;
        }
    }

    /// 🔓️ Returns the bytes `size` held for its filters and backdrop copy.
    pub fn settle(&mut self, size: ScopeSize) {
        self.reserved = self.reserved.saturating_sub(size.reserved);
    }

    /// 🪣️ A free texture of exactly this kind and size, else a fresh slot after evicting free textures the budget no longer holds; the flag says the owner must create it.
    pub fn acquire(&mut self, kind: ScopeTextureKind, size: [u32; 2]) -> (usize, bool) {
        let size = [rounded(size[0], self.max_side), rounded(size[1], self.max_side)];
        let frame = self.frame;
        if let Some((index, slot)) = self.slots.iter_mut().enumerate().filter_map(|(index, slot)| slot.as_mut().map(|slot| (index, slot))).find(|(_, slot)| !slot.busy && slot.key.is_none() && slot.kind == kind && slot.size == size) {
            slot.busy = true;
            slot.frame = frame;
            return (index, false);
        }
        let fresh = Slot { kind, size, busy: true, frame, key: None };
        for cached in [false, true] {
            for index in 0..self.slots.len() {
                if self.allocated_bytes() + fresh.bytes() <= self.budget {
                    break;
                }
                if self.slots[index].is_some_and(|slot| !slot.busy && (cached || slot.key.is_none())) {
                    self.slots[index] = None;
                    self.evicted.push(index);
                }
            }
        }
        let index = match self.slots.iter().position(Option::is_none) {
            Some(index) => index,
            None => {
                self.slots.push(None);
                self.slots.len() - 1
            }
        };
        self.slots[index] = Some(fresh);
        (index, true)
    }

    /// 📤️ Frees a slot for the next scope; with `key` its picture stays for a later request of the same key.
    pub fn release(&mut self, index: usize, key: Option<u64>) {
        if let Some(Some(slot)) = self.slots.get_mut(index) {
            slot.busy = false;
            slot.key = key;
        }
    }

    /// 🗃️ The slot still holding the picture of `key`, claimed until it is released again.
    pub fn cached(&mut self, key: u64) -> Option<usize> {
        let frame = self.frame;
        let (index, slot) = self.slots.iter_mut().enumerate().filter_map(|(index, slot)| slot.as_mut().map(|slot| (index, slot))).find(|(_, slot)| !slot.busy && slot.key == Some(key))?;
        slot.busy = true;
        slot.frame = frame;
        Some(index)
    }

    /// 🎞️ Ends a frame: drops every texture the frame did not use, so a closed canvas releases its memory, and returns the evicted slots.
    pub fn end_frame(&mut self) -> Vec<usize> {
        for (index, slot) in self.slots.iter_mut().enumerate() {
            match slot {
                Some(kept) if kept.frame == self.frame => kept.busy = false,
                Some(_) => {
                    *slot = None;
                    self.evicted.push(index);
                }
                None => {}
            }
        }
        self.frame += 1;
        self.reserved = 0;
        std::mem::take(&mut self.evicted)
    }

    /// ♻️ Frees every slot and reservation of a frame that was abandoned half way, forgetting its partial pictures.
    pub fn recycle(&mut self) {
        for slot in self.slots.iter_mut().flatten().filter(|slot| slot.busy) {
            slot.busy = false;
            slot.key = None;
        }
        self.reserved = 0;
    }

    /// 🧹️ The slots evicted since the last call, whose textures the owner must drop before it creates a fresh one.
    pub fn take_evicted(&mut self) -> Vec<usize> {
        std::mem::take(&mut self.evicted)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
