
/// 🧱️ Incrementally constructs replay ownership from one inflated chunk.
#[derive(semio_framework_value::RetireOwned)]
pub struct ChunkLoading {
    decoder: semio_s_artifact_bim_model_underlay_kit::paths::ChunkDecoder,
    sections: ReadySections,
    path: Option<ReadyPath>,
}
impl ChunkLoading {
    /// 🌱️ Inflates the chunk and prepares its incremental parser.
    pub fn new(chunk: &[u8], step: f64) -> Result<Self, PathError> {
        Ok(Self { decoder: semio_s_artifact_bim_model_underlay_kit::paths::ChunkDecoder::new(chunk, step)?, sections: ReadySections(Default::default()), path: None })
    }

    /// 👣️ Consumes one parser event, returning the replay once the chunk is valid.
    pub fn step(&mut self) -> Result<Option<ChunkReplay>, PathError> {
        use semio_s_artifact_bim_model_underlay_kit::paths::{ChunkEvent, Path};
        match self.decoder.step()? {
            ChunkEvent::Paths { block, layer, style } => self.sections.0.push_back(OwnedSection::Paths { block, layer, style, paths: ReadyPaths(Default::default()) }),
            ChunkEvent::PathStart { closed } => self.path = Some(ReadyPath(Path { closed, points: Vec::new() })),
            ChunkEvent::Point(point) => self.path.as_mut().ok_or(PathError::Encoding)?.0.points.push(point),
            ChunkEvent::PathEnd => {
                let path = self.path.take().ok_or(PathError::Encoding)?;
                if let Some(OwnedSection::Paths { paths, .. }) = self.sections.0.back_mut() { paths.0.push_back(path); } else { return Err(PathError::Encoding); }
            }
            ChunkEvent::Texts { block, layer, style } => self.sections.0.push_back(OwnedSection::Texts { block, layer, style, texts: ReadyTexts(Default::default()) }),
            ChunkEvent::Text(text) => if let Some(OwnedSection::Texts { texts, .. }) = self.sections.0.back_mut() { texts.0.push_back(text); } else { return Err(PathError::Encoding); },
            ChunkEvent::Inserts => self.sections.0.push_back(OwnedSection::Inserts(ReadyInserts(Default::default()))),
            ChunkEvent::Insert(insert) => if let Some(OwnedSection::Inserts(inserts)) = self.sections.0.back_mut() { inserts.0.push_back(insert); } else { return Err(PathError::Encoding); },
            ChunkEvent::Progress => {}
            ChunkEvent::Done => {
                if self.path.is_some() { return Err(PathError::Encoding); }
                return Ok(Some(ChunkReplay { sections: ReadySections(std::mem::take(&mut self.sections.0)), active: None, text: None, path: None, insert: None }));
            }
        }
        Ok(None)
    }
}
