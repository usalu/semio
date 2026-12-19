//! 📝️ Original authored text of one stored drawing: its portable view, the leased source and the bounded read that hands the lease out. See [`super`].

use super::*;
use semio_framework_value::retirement::arc_custody::ArcLease;

#[path = "📤️transfer/🦀️.rs"]
mod transfer;
pub use transfer::DrawingTextTransfer;

/// 🔤️ Portable authored text placement: catalog font, affine, opacity, solid fill and plain outline; clipped or gradient text is not portable.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextSceneView {
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub family: DrawingFontFamily,
    pub transform: [f64; 6],
    pub opacity: f64,
    pub fill: Option<[f64; 4]>,
    pub stroke: Option<RectangleStroke>,
}
semio_framework_value::artifact_retire_leaf!(TextSceneView);

fn text_view(node: &StoredNode) -> Option<TextSceneView> {
    let DrawingNode::Text { x, y, size, family, .. } = &node.node else { return None };
    node.clip.is_none().then_some(())?;
    Some(TextSceneView { x: *x, y: *y, size: *size, family: *family, transform: node.transform.0, opacity: node.opacity, fill: portable_fill(&node.fill)?, stroke: portable_stroke(&node.stroke)? })
}

/// 🔢️ Fixed-size decimal spelling of one `u64`, written under paid work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawingTextDecimal {
    digits: [u8; 20],
    len: u8,
}
semio_framework_value::artifact_retire_leaf!(DrawingTextDecimal);

impl DrawingTextDecimal {
    pub fn demand() -> RetirementDemand {
        header::<Self>()
    }
    pub const fn work_demand() -> u64 {
        1
    }
    pub fn write(value: u64, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        turn!(effect, "text decimal receipt", {
            if output.is_some() {
                return Err(invalid());
            }
            let demand = Self::demand();
            if !admits(effect, demand, Self::work_demand())? {
                return Ok(None);
            }
            pay(effect, Self::work_demand())?;
            let (mut digits, mut len, mut rest) = ([0u8; 20], 0usize, value);
            loop {
                digits[19 - len] = b'0' + (rest % 10) as u8;
                len += 1;
                rest /= 10;
                if rest == 0 {
                    break;
                }
            }
            digits.rotate_left(20 - len);
            *output = Some(Self { digits, len: len as u8 });
            Ok(Some(receipt(demand)))
        })
    }
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.digits[..usize::from(self.len)]).unwrap_or_default()
    }
}

/// 🎟️ Leased original text of one stored drawing, bound to the exact store identity and epoch that issued it.
#[derive(semio_framework_value::RetireOwned)]
pub struct DrawingTextSource {
    pub content: ArcLease<String>,
    pub view: TextSceneView,
    pub handle: [u8; 64],
    pub owner: u64,
    pub epoch: u64,
}

/// 📤️ Authored text copied out of its lease together with the identity of the store that issued it.
#[derive(semio_framework_value::RetireOwned)]
pub struct DrawingTextTransferOutput {
    pub content: String,
    pub view: TextSceneView,
    pub handle: [u8; 64],
    pub owner: u64,
    pub epoch: u64,
}

/// 📖️ Resumable read of the original text of one stored drawing; it binds the store identity and epoch on its first turn.
#[derive(Clone, Copy, Debug)]
pub struct DrawingTextRead {
    key: [u8; 64],
    state: DrawingReadState,
    bound: Option<(u64, u64)>,
    taken: bool,
}

impl DrawingTextRead {
    pub fn admit_demand() -> RetirementDemand {
        header::<Self>()
    }
    pub const fn admit_work_demand() -> u64 {
        1
    }
    pub fn take_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<DrawingTextSource>>(), depth: 1, ..Default::default() }
    }
    pub const fn take_work_demand() -> u64 {
        1
    }
    pub fn admit(key: &[u8; 64], output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        turn!(effect, "text read admission receipt", {
            if output.is_some() {
                return Err(invalid());
            }
            let demand = Self::admit_demand();
            if !admits(effect, demand, Self::admit_work_demand())? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            pay(effect, Self::admit_work_demand())?;
            *output = Some(Self { key: *key, state: DrawingReadState::Progress, bound: None, taken: false });
            Ok(RetainedCloneStep::Complete(receipt(demand)))
        })
    }
    pub fn next_demand(&self, _store: &DrawingStore, _body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        Ok(match self.state {
            DrawingReadState::Progress => (Self::admit_demand(), 1),
            DrawingReadState::Ready => (Self::take_demand(), Self::take_work_demand()),
            DrawingReadState::Absent | DrawingReadState::Unsupported => return Err(invalid()),
        })
    }
    pub fn step(&mut self, store: &DrawingStore, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<DrawingReadStep> {
        turn!(effect, "text read step receipt", {
            if self.state != DrawingReadState::Progress {
                return Err(invalid());
            }
            let demand = Self::admit_demand();
            if !admits(effect, demand, 1)? {
                return Ok(DrawingReadStep { state: self.state, progress: Default::default() });
            }
            pay(effect, 1)?;
            self.state = match stored(store, &self.key) {
                None => DrawingReadState::Absent,
                Some(pack) => match pack.text.as_ref().and_then(|text| text_view(&text.node)) {
                    Some(_) => {
                        self.bound = Some((store.identity, store.epoch));
                        DrawingReadState::Ready
                    }
                    None => DrawingReadState::Unsupported,
                },
            };
            Ok(DrawingReadStep { state: self.state, progress: receipt(demand) })
        })
    }
    pub fn take_source(&mut self, store: &DrawingStore, output: &mut Option<DrawingTextSource>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        turn!(effect, "text source handback receipt", {
            if self.state != DrawingReadState::Ready || self.taken || output.is_some() || self.bound != Some((store.identity, store.epoch)) {
                return Err(invalid());
            }
            let demand = Self::take_demand();
            if !admits(effect, demand, Self::take_work_demand())? {
                return Ok(None);
            }
            let text = stored(store, &self.key).and_then(|pack| pack.text.as_ref()).ok_or_else(invalid)?;
            let view = text_view(&text.node).ok_or_else(invalid)?;
            pay(effect, Self::take_work_demand())?;
            *output = Some(DrawingTextSource { content: ArcLease::new(std::sync::Arc::clone(&text.content)), view, handle: self.key, owner: store.identity, epoch: store.epoch });
            self.taken = true;
            Ok(Some(receipt(demand)))
        })
    }
}
