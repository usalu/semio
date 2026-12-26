//! 🖼️ A frame is a variant with named fields, which the owned receiver derive cannot express: it receives as one record per variant and moves the finished record into its `Frame`.
use crate::{Frame, LayoutBounds, LayoutRect};
use semio_framework_dsl_record::receiving::owned::DslOwnedReceivingField;
use semio_framework_dsl_record::transparent::{TransparentField, TransparentReceiving};
use semio_framework_dsl_record_derive::DslOwnedReceiving;
use semio_framework_value::RetireOwned;

/// ▭️ The received fields of `Frame::Rect`, in wire order.
#[derive(DslOwnedReceiving, RetireOwned)]
pub struct RectFrame {
    id: String,
    layer_id: String,
    #[dsl(block)]
    bounds: LayoutBounds,
    locked: Option<bool>,
    visible: Option<bool>,
    fill: Option<[f32; 4]>,
    stroke: Option<[f32; 4]>,
}

/// 🔤️ The received fields of `Frame::Text`, in wire order.
#[derive(DslOwnedReceiving, RetireOwned)]
pub struct TextFrame {
    id: String,
    layer_id: String,
    #[dsl(block)]
    bounds: LayoutBounds,
    locked: Option<bool>,
    visible: Option<bool>,
    story_id: String,
    thread_next: Option<String>,
    columns: u32,
    #[dsl(block)]
    inset: LayoutRect,
    wrap_mode: String,
}

/// 🏞️ The received fields of `Frame::Image`, in wire order.
#[derive(DslOwnedReceiving, RetireOwned)]
pub struct ImageFrame {
    id: String,
    layer_id: String,
    #[dsl(block)]
    bounds: LayoutBounds,
    locked: Option<bool>,
    visible: Option<bool>,
    link_id: String,
}

/// 🧾️ The tagged records a frame statement is received as; the keywords are the frame's own.
#[derive(DslOwnedReceiving, RetireOwned)]
pub enum FrameRecord {
    Rect(RectFrame),
    Text(TextFrame),
    Image(ImageFrame),
}

impl TransparentField for Frame {
    type Inner = FrameRecord;

    fn wrap(record: FrameRecord) -> Self {
        match record {
            FrameRecord::Rect(RectFrame { id, layer_id, bounds, locked, visible, fill, stroke }) => Self::Rect { id, layer_id, bounds, locked, visible, fill, stroke },
            FrameRecord::Text(TextFrame { id, layer_id, bounds, locked, visible, story_id, thread_next, columns, inset, wrap_mode }) => Self::Text { id, layer_id, bounds, locked, visible, story_id, thread_next, columns, inset, wrap_mode },
            FrameRecord::Image(ImageFrame { id, layer_id, bounds, locked, visible, link_id }) => Self::Image { id, layer_id, bounds, locked, visible, link_id },
        }
    }
}

impl DslOwnedReceivingField for Frame {
    type Cursor = TransparentReceiving<Self>;
    const RECEIVES_STATEMENT: bool = true;

    fn receiving_cursor() -> Self::Cursor {
        Default::default()
    }
}
