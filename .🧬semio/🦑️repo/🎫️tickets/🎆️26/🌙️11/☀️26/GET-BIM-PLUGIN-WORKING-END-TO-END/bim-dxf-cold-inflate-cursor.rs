
/// 🧵️ Experimental cold inflater: the caller keeps the same compressed bytes for every turn.
struct ColdChunkInflation {
    inflater: Inflater,
    raw: Vec<u8>,
    at: usize,
    pending: Option<u8>,
    done: bool,
    fault: Option<PathError>,
}
impl ColdChunkInflation {
    fn new(chunk: &[u8]) -> Result<Self, PathError> {
        if chunk.len() > CHUNK_BYTES { return Err(PathError::TooLarge); }
        Ok(Self { inflater: Inflater::new(), raw: Vec::new(), at: 0, pending: None, done: false, fault: None })
    }

    fn advance(&mut self, chunk: &[u8], budget: usize) -> (usize, Result<bool, PathError>) {
        if let Some(error) = self.fault { return (0, Err(error)); }
        if self.done { return (0, Ok(true)); }
        if self.at > chunk.len() { self.fault = Some(PathError::Truncated); return (0, Err(PathError::Truncated)); }
        for action in 0..budget {
            if self.pending.is_none() && self.at < chunk.len() {
                self.pending = Some(chunk[self.at]);
                self.at += 1;
            }
            match self.inflater.advance(&mut self.pending, self.at >= chunk.len()) {
                Ok(InflateOutcome::NeedInput) => {}
                Ok(InflateOutcome::Wrote(byte)) => {
                    if self.raw.len() >= INFLATED_BYTES {
                        self.fault = Some(PathError::TooLarge);
                        return (action + 1, Err(PathError::TooLarge));
                    }
                    self.raw.push(byte);
                }
                Ok(InflateOutcome::Done) => { self.done = true; return (action + 1, Ok(true)); }
                Err(error) => {
                    let mapped = match error { DeflateError::UnexpectedEnd => PathError::Truncated, DeflateError::OutputLimitExceeded => PathError::TooLarge, _ => PathError::Encoding };
                    self.fault = Some(mapped);
                    return (action + 1, Err(mapped));
                }
            }
        }
        (budget, Ok(false))
    }
}
