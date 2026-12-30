trait RgbaSampleSource {
    fn pixel_count(&self) -> usize;
    fn pixel(&self, index: usize) -> Option<[u8; 4]>;
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PagedFilterPhase { Score, Filter, Samples, Done, Cancelled }

struct PagedAdaptive<S> {
    source: Option<S>,
    width: usize,
    height: usize,
    row: usize,
    column: usize,
    channel: usize,
    phase: PagedFilterPhase,
    scores: [i64; 5],
    neighbors: Option<[[u8; 4]; 4]>,
    selected: usize,
}

impl<S: RgbaSampleSource> PagedAdaptive<S> {
    fn new(source: &mut Option<S>, width: usize, height: usize) -> Result<Self, &'static str> {
        let pixels = source.as_ref().ok_or("source")?.pixel_count();
        if width == 0 || height == 0 || width.checked_mul(height) != Some(pixels) {
            return Err("extent");
        }
        Ok(Self {
            source: source.take(), width, height, row: 0, column: 0, channel: 0,
            phase: PagedFilterPhase::Score, scores: [0; 5], neighbors: None, selected: 0,
        })
    }

    fn advance(&mut self, work_limit: usize, output: &mut [u8]) -> Result<(usize, usize, bool), &'static str> {
        if self.phase == PagedFilterPhase::Cancelled { return Err("cancelled"); }
        if self.phase == PagedFilterPhase::Done { return Err("complete"); }
        let (mut work, mut emitted) = (0, 0);
        while work < work_limit && self.phase != PagedFilterPhase::Done {
            if self.phase != PagedFilterPhase::Score && emitted == output.len() { break; }
            if self.phase == PagedFilterPhase::Filter {
                output[emitted] = self.selected as u8;
                emitted += 1;
                self.phase = PagedFilterPhase::Samples;
            } else if let Some(neighbors) = self.neighbors {
                let [value, left, above, corner] = neighbors.map(|pixel| pixel[self.channel]);
                let masks = [0, left, above, ((u16::from(left) + u16::from(above)) / 2) as u8, paeth(left, above, corner)];
                if self.phase == PagedFilterPhase::Score {
                    for (score, predictor) in self.scores.iter_mut().zip(masks) {
                        *score += i64::from((value.wrapping_sub(predictor) as i8).unsigned_abs());
                    }
                } else {
                    output[emitted] = value.wrapping_sub(masks[self.selected]);
                    emitted += 1;
                }
                self.step_channel();
            } else {
                self.neighbors = Some(self.read_neighbors()?);
            }
            work += 1;
        }
        Ok((work, emitted, self.phase == PagedFilterPhase::Done))
    }

    fn take_source(&mut self) -> Option<S> {
        match self.phase {
            PagedFilterPhase::Done | PagedFilterPhase::Cancelled => self.source.take(),
            _ => None,
        }
    }

    fn cancel(&mut self) {
        if self.phase != PagedFilterPhase::Done { self.phase = PagedFilterPhase::Cancelled; }
    }

    fn read_neighbors(&self) -> Result<[[u8; 4]; 4], &'static str> {
        let source = self.source.as_ref().ok_or("source")?;
        let index = self.row * self.width + self.column;
        let zero = [0; 4];
        Ok([
            source.pixel(index).ok_or("pixel")?,
            if self.column > 0 { source.pixel(index - 1).ok_or("left")? } else { zero },
            if self.row > 0 { source.pixel(index - self.width).ok_or("above")? } else { zero },
            if self.row > 0 && self.column > 0 { source.pixel(index - self.width - 1).ok_or("corner")? } else { zero },
        ])
    }

    fn step_channel(&mut self) {
        self.channel += 1;
        if self.channel < 4 { return; }
        self.channel = 0;
        self.neighbors = None;
        self.column += 1;
        if self.column < self.width { return; }
        self.column = 0;
        if self.phase == PagedFilterPhase::Score {
            self.selected = (0..5).min_by_key(|&index| self.scores[index]).unwrap_or(0);
            self.phase = PagedFilterPhase::Filter;
            return;
        }
        self.row += 1;
        self.scores = [0; 5];
        self.phase = if self.row == self.height { PagedFilterPhase::Done } else { PagedFilterPhase::Score };
    }
}
