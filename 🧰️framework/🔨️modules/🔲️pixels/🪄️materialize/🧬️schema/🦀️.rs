//! 🧬️ The layer value, its intents and witnesses, the host blob interface and the refusals (`🔣️.json`).
use semio_framework_pixels::editing::{PixelEditError, PixelOperation};
pub use semio_framework_pixels_adjust::{AdjustError, Channel, Distribution, Effect, GradientStop, Retouch, Shape, Stroke, TonalRange};
pub use semio_framework_pixels_resample::{Filter, Matrix, ResampleError};
use semio_framework_pixels_tiles::{TileError, TileHash, TiledImageRef};
use std::sync::Arc;

/// 🗃️ The smallest blob cache a [`crate::Materializer`] works with.
pub const MINIMUM_CACHE_BYTES: usize = 2 * 1024 * 1024;

/// 🔑️ The identity of a layer value: the root of stored pixels, or the hash of how derived ones are made.
pub type ValueId = [u8; 32];

/// 🔢️ The most spans a selection carries inside an edit.
pub const MAXIMUM_INLINE_SPANS: usize = 512;

/// 🖌️ The points one unit of a stroke walks at once.
pub const PAINT_CHUNK_POINTS: usize = 2_048;
/// 📚️ The most points of one stroke.
pub const MAXIMUM_PAINT_POINTS: usize = 131_072;
/// 📦️ The most sample bytes a pixel write carries inside an edit.
pub const MAXIMUM_WRITE_SAMPLE_BYTES: usize = 65_536;

/// 🧵️ A run of `length` pixels from the row-major index `start` of a written rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub start: u32,
    pub length: u32,
}

/// 🔲️ RGBA8 samples written into the `width × height` rectangle at `x, y`. `runs` names the written pixels of the
/// rectangle, ascending and disjoint, none meaning all of them; `samples` holds the written pixels alone, in that order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PixelWrite {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub runs: Arc<[Run]>,
    pub samples: Arc<[u8]>,
}

/// 📏️ A run of `length` pixels from the row-major index `start`, selected with `coverage`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: u32,
    pub length: u32,
    pub coverage: u8,
}

/// 🎯️ The coverage that limits an edit: disjoint ascending spans, or a tiled mask of the input's extent whose alpha is
/// the coverage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selection {
    Spans(Arc<[Span]>),
    Mask(TiledImageRef),
}

/// 🎬️ The kind of an edit.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Operation(PixelOperation),
    Flood { x: u32, y: u32, tolerance: u8, operation: PixelOperation },
    /// ↔️ The whole image at another size.
    Resize { width: u32, height: u32, filter: Filter },
    /// 🌀️ The whole image under `matrix` on a `width × height` canvas.
    Transform { width: u32, height: u32, matrix: Matrix, filter: Filter },
    /// 🫳️ The selected pixels moved by `matrix` and dropped onto the rest. The result is the window of input coordinates at
    /// `x, y` with `width × height`, so it can grow beyond the input.
    TransformSelection { x: i32, y: i32, width: u32, height: u32, matrix: Matrix, filter: Filter },
    Effect(Effect),
    Retouch { retouch: Retouch, stroke: Stroke },
    /// ✂️ A later part of a stroke authored in parts: its paint is measured against `original`, the value the target had
    /// before the first part, and a pixel keeps the painting farthest from it.
    StrokePart { operation: PixelOperation, original: LayerImage },
    /// 🎭️ A mask image as masks are painted: white, with its coverage in alpha.
    NormaliseMask,
    /// 🌗️ A gradient blended into a normalised mask: its grey level over the coverage, weighted by its alpha.
    MaskGradient(Effect),
    Write(PixelWrite),
}

/// ✍️ What an edit does to its input, stated without pixels; no selection means the whole image.
#[derive(Clone, Debug, PartialEq)]
pub struct Intent {
    pub action: Action,
    pub selection: Option<Selection>,
}

impl Intent {
    pub fn new(action: Action) -> Self {
        Self { action, selection: None }
    }

    pub fn operation(operation: PixelOperation) -> Self {
        Self::new(Action::Operation(operation))
    }

    pub fn flood(x: u32, y: u32, tolerance: u8, operation: PixelOperation) -> Self {
        Self { action: Action::Flood { x, y, tolerance, operation }, selection: None }
    }

    pub fn within(self, selection: Selection) -> Self {
        Self { selection: Some(selection), ..self }
    }
}

/// 👁️ What the author of an edit computed: from the input value `input` the edit made `result`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Witness {
    pub input: ValueId,
    pub result: TiledImageRef,
}

/// 🖼️ A layer image: stored pixels, or an input and the intent applied to it.
#[derive(Clone, Debug, PartialEq)]
pub enum LayerImage {
    Stored(TiledImageRef),
    Derived(Arc<Derived>),
}

/// 🌱️ An unsettled edit of a layer image.
#[derive(Clone, Debug, PartialEq)]
pub struct Derived {
    pub id: ValueId,
    pub width: u32,
    pub height: u32,
    pub input: LayerImage,
    pub intent: Intent,
    pub witness: Option<Witness>,
}

/// 🗄️ The blob store behind the cache: a folder, the hub, or a generator in a test.
pub trait BlobHost {
    /// 📤️ The raw bytes of a blob, `None` while it is not available.
    fn load(&mut self, hash: &TileHash) -> Option<Vec<u8>>;
    /// 📥️ Keeps a blob the materializer made.
    fn store(&mut self, hash: TileHash, bytes: Vec<u8>);
}

/// 🚦️ Where a job stands after a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Running,
    /// ⏳️ The host does not have this blob yet; the job waits and can be stepped again.
    Pending(TileHash),
    Done(TiledImageRef),
}

/// ⚖️ A node whose recomputed result differs from the recorded witness, which stays the value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mismatch {
    pub id: ValueId,
    pub recorded: TiledImageRef,
    pub computed: TiledImageRef,
}

/// ⛔️ Why an intent cannot be recorded or computed.
#[derive(Clone, Debug, PartialEq)]
pub enum MaterializeError {
    /// 🚫️ No window kernel computes this operation, or a flood does not fill.
    Unsupported,
    Pixels(PixelEditError),
    Tiles(TileError),
    Resample(ResampleError),
    Adjust(AdjustError),
}

impl From<PixelEditError> for MaterializeError {
    fn from(error: PixelEditError) -> Self {
        Self::Pixels(error)
    }
}

impl From<TileError> for MaterializeError {
    fn from(error: TileError) -> Self {
        Self::Tiles(error)
    }
}

impl From<ResampleError> for MaterializeError {
    fn from(error: ResampleError) -> Self {
        Self::Resample(error)
    }
}

impl From<AdjustError> for MaterializeError {
    fn from(error: AdjustError) -> Self {
        Self::Adjust(error)
    }
}
