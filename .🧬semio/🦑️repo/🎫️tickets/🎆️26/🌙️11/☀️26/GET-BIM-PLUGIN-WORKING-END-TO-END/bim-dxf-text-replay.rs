
/// 🧺️ A text queue whose elements are always ready to retire: Text owns only plain fields and a String.
struct ReadyTexts(std::collections::VecDeque<semio_s_artifact_bim_model_underlay_kit::paths::Text>);

impl semio_framework_value::retirement::RetireOwned for ReadyTexts {
    type RetirementCursor = <std::collections::VecDeque<semio_s_artifact_bim_model_underlay_kit::paths::Text> as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::RetireOwned::retirement_seed(self.0) }
    fn retirement_ready(&self) -> bool { true }
    fn retirement_always_ready() -> bool { true }
    fn controlled_retirement_supported() -> bool { <std::collections::VecDeque<semio_s_artifact_bim_model_underlay_kit::paths::Text> as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
}

/// 🧵️ Incremental replay of a direct text-only chunk.
#[derive(semio_framework_value::RetireOwned)]
pub struct TextReplay {
    texts: ReadyTexts,
    cursor: semio_s_artifact_bim_model_underlay_kit::stroke_font::StrokeCursor,
    layer: u32,
    style: u32,
    hidden: bool,
}

impl TextReplay {
    /// 🌱️ Retains the decoded texts and their resolved drawing attributes.
    pub fn new(texts: Vec<semio_s_artifact_bim_model_underlay_kit::paths::Text>, layer: u32, style: u32, hidden: bool) -> Self {
        Self { texts: ReadyTexts(texts.into()), cursor: Default::default(), layer, style, hidden }
    }

    /// 👣️ Advances one character or one glyph stroke, or retires one hidden text.
    pub fn step(&mut self, visit: &mut dyn FnMut(Line<'_>)) -> bool {
        let Some(text) = self.texts.0.front() else { return true };
        let complete = self.hidden || self.cursor.step(text, &mut |points| visit(Line { layer: self.layer, style: self.style, text: true, closed: false, points }));
        if complete {
            self.texts.0.pop_front();
            self.cursor = Default::default();
        }
        self.texts.0.is_empty()
    }
}
