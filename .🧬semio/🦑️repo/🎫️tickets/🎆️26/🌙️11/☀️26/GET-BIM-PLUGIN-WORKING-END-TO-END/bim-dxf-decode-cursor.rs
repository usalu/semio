
/// 📦️ A decoded record or one coordinate from a drawing chunk.
#[derive(Debug, PartialEq)]
pub enum ChunkEvent {
    Paths { block: Option<u32>, layer: Option<u32>, style: u32 },
    PathStart { closed: bool },
    Point(P),
    PathEnd,
    Texts { block: Option<u32>, layer: Option<u32>, style: u32 },
    Text(Text),
    Inserts,
    Insert(Insert),
    Progress,
    Done,
}

#[derive(semio_framework_value::RetireOwned)]
enum DecodePhase {
    Header,
    Paths { left: u64, previous: [i64; 2] },
    Path { left: u64, paths_left: u64, previous: [i64; 2] },
    Texts { left: u64, previous: [i64; 2] },
    Text { left: u64, previous: [i64; 2], end: usize, value: Text },
    Inserts { left: u64 },
    Done,
}

/// 🧵️ A chunk parser that retains inflated bytes and consumes one record or coordinate per step.
#[derive(semio_framework_value::RetireOwned)]
pub struct ChunkDecoder {
    raw: Vec<u8>,
    at: usize,
    step: f64,
    phase: DecodePhase,
}

impl ChunkDecoder {
    /// 🌱️ Inflates and validates the chunk envelope, then starts its record cursor.
    pub fn new(chunk: &[u8], step: f64) -> Result<Self, PathError> {
        check_step(step)?;
        if chunk.len() > CHUNK_BYTES { return Err(PathError::TooLarge); }
        let raw = inflate(chunk, INFLATED_BYTES).map_err(|error| match error {
            DeflateError::UnexpectedEnd => PathError::Truncated,
            DeflateError::OutputLimitExceeded => PathError::TooLarge,
            _ => PathError::Encoding,
        })?;
        Ok(Self { raw, at: 0, step, phase: DecodePhase::Header })
    }

    /// 👣️ Consumes at most one record header, coordinate, text character or insert.
    pub fn step(&mut self) -> Result<ChunkEvent, PathError> {
        let phase = std::mem::replace(&mut self.phase, DecodePhase::Done);
        let mut reader = Reader { bytes: &self.raw, at: self.at };
        let (phase, event) = match phase {
            DecodePhase::Done => (DecodePhase::Done, ChunkEvent::Done),
            DecodePhase::Header if reader.left() == 0 => (DecodePhase::Done, ChunkEvent::Done),
            DecodePhase::Header => match reader.varint()? {
                0 => {
                    let (block, layer, style) = (reader.index()?, reader.index()?, reader.number()?);
                    let left = reader.count(3)?;
                    (DecodePhase::Paths { left, previous: [0; 2] }, ChunkEvent::Paths { block, layer, style })
                }
                1 => {
                    let left = reader.count(INSERT_BYTES)?;
                    (DecodePhase::Inserts { left }, ChunkEvent::Inserts)
                }
                2 => {
                    let (block, layer, style) = (reader.index()?, reader.index()?, reader.number()?);
                    let left = reader.count(TEXT_BYTES)?;
                    (DecodePhase::Texts { left, previous: [0; 2] }, ChunkEvent::Texts { block, layer, style })
                }
                _ => return Err(PathError::Encoding),
            },
            DecodePhase::Paths { left: 0, .. } | DecodePhase::Texts { left: 0, .. } | DecodePhase::Inserts { left: 0 } => (DecodePhase::Header, ChunkEvent::Progress),
            DecodePhase::Paths { left, previous } => {
                let header = reader.varint()?;
                let count = header >> 1;
                if count == 0 { return Err(PathError::Empty); }
                if count > (reader.left() / 2) as u64 { return Err(PathError::Truncated); }
                (DecodePhase::Path { left: count, paths_left: left - 1, previous }, ChunkEvent::PathStart { closed: header & 1 == 1 })
            }
            DecodePhase::Path { left: 0, paths_left, previous } => (DecodePhase::Paths { left: paths_left, previous }, ChunkEvent::PathEnd),
            DecodePhase::Path { left, paths_left, mut previous } => {
                previous[0] = reader.delta(previous[0])?;
                previous[1] = reader.delta(previous[1])?;
                let point = [self.step * previous[0] as f64, self.step * previous[1] as f64];
                (DecodePhase::Path { left: left - 1, paths_left, previous }, ChunkEvent::Point(point))
            }
            DecodePhase::Texts { left, mut previous } => {
                previous[0] = reader.delta(previous[0])?;
                previous[1] = reader.delta(previous[1])?;
                let mut matrix = [0.0, 0.0, 0.0, 0.0, self.step * previous[0] as f64, self.step * previous[1] as f64];
                for value in &mut matrix[..4] { *value = f64::from(reader.single()?); }
                let anchor = reader.take(1)?[0];
                if anchor >= 16 || anchor % 4 == 3 { return Err(PathError::Encoding); }
                let fit = reader.single()?;
                let length = reader.count(1)? as usize;
                if length > MAX_TEXT_BYTES { return Err(PathError::TooLarge); }
                let start = reader.at;
                reader.take(length)?;
                reader.at = start;
                let value = Text { matrix, anchor, fit, text: String::new() };
                (DecodePhase::Text { left: left - 1, previous, end: start + length, value }, ChunkEvent::Progress)
            }
            DecodePhase::Text { left, previous, end, mut value } => {
                if reader.at == end {
                    (DecodePhase::Texts { left, previous }, ChunkEvent::Text(value))
                } else {
                    let first = reader.bytes[reader.at];
                    let width = match first { 0x00..=0x7f => 1, 0xc2..=0xdf => 2, 0xe0..=0xef => 3, 0xf0..=0xf4 => 4, _ => 0 };
                    let character = if width > 0 && width <= end - reader.at {
                        std::str::from_utf8(&reader.bytes[reader.at..reader.at + width]).ok().and_then(|part| part.chars().next())
                    } else { None };
                    let Some(character) = character else {
                        self.phase = DecodePhase::Text { left, previous, end, value };
                        return Err(PathError::Encoding);
                    };
                    reader.at += width;
                    value.text.push(character);
                    (DecodePhase::Text { left, previous, end, value }, ChunkEvent::Progress)
                }
            }
            DecodePhase::Inserts { left } => {
                let block = reader.number()?;
                let layer = reader.index()?.ok_or(PathError::Layer)?;
                let style = reader.number()?;
                let mut matrix = [0.0; 6];
                for value in &mut matrix { *value = reader.real()?; }
                (DecodePhase::Inserts { left: left - 1 }, ChunkEvent::Insert(Insert { block, layer, style, matrix }))
            }
        };
        self.at = reader.at;
        self.phase = phase;
        Ok(event)
    }
}
