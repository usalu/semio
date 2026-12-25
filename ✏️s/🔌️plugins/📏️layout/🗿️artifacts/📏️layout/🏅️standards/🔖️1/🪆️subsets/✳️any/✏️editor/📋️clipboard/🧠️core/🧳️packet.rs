//! 🧳️ Native representation of the schema-defined Layout Clipboard packet.
use semio_framework_value::{FromValue, ToValue};
use semio_s_artifact_layout_layout_model::{CharacterStyle, Frame, FrameGroup, ImageLink, ParagraphStyle, TextStory};

/// 📋️ Frames with the story, style and link rows they reference.
#[derive(Clone, Debug, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct LayoutClipboard {
    pub schema: String,
    pub frames: Vec<Frame>,
    pub stories: Vec<TextStory>,
    pub links: Vec<ImageLink>,
    pub paragraph_styles: Vec<ParagraphStyle>,
    pub character_styles: Vec<CharacterStyle>,
    pub groups: Vec<FrameGroup>,
}
