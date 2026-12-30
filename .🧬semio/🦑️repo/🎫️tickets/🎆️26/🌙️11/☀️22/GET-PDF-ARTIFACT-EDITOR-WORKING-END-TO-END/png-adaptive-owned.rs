#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Score,
    FilterByte,
    Samples,
    Done,
    Cancelled,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct FilterTurn {
    work: usize,
    output: usize,
    finished_pixels: usize,
    output_blocked: bool,
    done: bool,
}

struct OwnedFilter {
    rgba: Vec<u8>,
    stride: usize,
    height: usize,
    row: usize,
    column: usize,
    scores: [i64; 5],
    phase: Phase,
    kind: u8,
    emitted_samples: usize,
}

impl OwnedFilter {
    fn new(source: &mut Option<Vec<u8>>, width: usize, height: usize) -> Result<Self, &'static str> {
        let bytes = source.as_ref().ok_or("source")?;
        let stride = width.checked_mul(4).filter(|n| *n > 0).ok_or("extent")?;
        if height == 0 || stride.checked_mul(height) != Some(bytes.len()) {
            return Err("extent");
        }
        let rgba = source.take().ok_or("source")?;
        Ok(Self {
            rgba,
            stride,
            height,
            row: 0,
            column: 0,
            scores: [0; 5],
            phase: Phase::Score,
            kind: 0,
            emitted_samples: 0,
        })
    }

    fn advance(&mut self, work: usize, output: &mut [u8]) -> Result<FilterTurn, &'static str> {
        match self.phase {
            Phase::Done => return Err("complete"),
            Phase::Cancelled => return Err("cancelled"),
            _ => {}
        }
        let mut turn = FilterTurn::default();
        while turn.work < work && self.phase != Phase::Done {
            let start = self.row * self.stride;
            let row = &self.rgba[start..start + self.stride];
            let older = self.rgba.get(start.saturating_sub(self.stride)..start);
            let previous = older.filter(|bytes| !bytes.is_empty());
            match self.phase {
                Phase::Score => {
                    accumulate_scores(row, previous, 4, self.column..self.column + 1, &mut self.scores);
                    self.column += 1;
                    if self.column == self.stride {
                        self.kind = (0..5).min_by_key(|&index| self.scores[index]).unwrap_or(0) as u8;
                        self.column = 0;
                        self.phase = Phase::FilterByte;
                    }
                }
                Phase::FilterByte => {
                    let Some(slot) = output.get_mut(turn.output) else {
                        turn.output_blocked = true;
                        break;
                    };
                    *slot = self.kind;
                    turn.output += 1;
                    self.phase = Phase::Samples;
                }
                Phase::Samples => {
                    let Some(slot) = output.get_mut(turn.output) else {
                        turn.output_blocked = true;
                        break;
                    };
                    *slot = filter_sample(row, previous, self.column, self.kind);
                    turn.output += 1;
                    self.emitted_samples += 1;
                    self.column += 1;
                    if self.column == self.stride {
                        self.row += 1;
                        self.column = 0;
                        self.scores = [0; 5];
                        self.phase = if self.row == self.height { Phase::Done } else { Phase::Score };
                    }
                }
                Phase::Done | Phase::Cancelled => unreachable!(),
            }
            turn.work += 1;
        }
        turn.finished_pixels = self.emitted_samples / 4;
        turn.done = self.phase == Phase::Done;
        Ok(turn)
    }

    fn cancel(&mut self) {
        if self.phase != Phase::Done {
            self.phase = Phase::Cancelled;
        }
    }
}

fn filter_sample(row: &[u8], previous: Option<&[u8]>, index: usize, kind: u8) -> u8 {
    let left = index.checked_sub(4).map_or(0, |column| row[column]);
    let above = previous.map_or(0, |bytes| bytes[index]);
    let corner = index.checked_sub(4).and_then(|column| previous.map(|bytes| bytes[column])).unwrap_or(0);
    let predictor = match kind {
        0 => 0,
        1 => left,
        2 => above,
        3 => ((u16::from(left) + u16::from(above)) / 2) as u8,
        4 => paeth(left, above, corner),
        _ => unreachable!(),
    };
    row[index].wrapping_sub(predictor)
}
