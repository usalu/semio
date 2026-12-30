#[derive(Debug, PartialEq, Eq)]
enum FilterState { Scoring, Emitting, Done, Cancelled }

struct SlicedFilter {
    row: usize,
    offset: usize,
    scores: [i64; 5],
    kind: u8,
    state: FilterState,
    emitted: usize,
}

impl SlicedFilter {
    fn new() -> Self {
        Self { row: 0, offset: 0, scores: [0; 5], kind: 0, state: FilterState::Scoring, emitted: 0 }
    }

    fn advance(&mut self, rgba: &[u8], width: usize, height: usize, out: &mut Vec<u8>, budget: usize) -> Result<usize, &'static str> {
        if matches!(self.state, FilterState::Cancelled | FilterState::Done) { return Err("terminal"); }
        let stride = width.checked_mul(4).filter(|n| *n > 0).ok_or("extent")?;
        let pixels = stride.checked_mul(height).filter(|_| height > 0).ok_or("extent")?;
        if rgba.len() != pixels { return Err("extent"); }
        let mut spent = 0;
        while spent < budget && self.state != FilterState::Done {
            let start = self.row * stride;
            let cur = &rgba[start..start + stride];
            let prev = if self.row == 0 { None } else { Some(&rgba[start-stride..start]) };
            match self.state {
                FilterState::Scoring => {
                    accumulate_scores(cur, prev, 4, self.offset..self.offset + 1, &mut self.scores);
                    self.offset += 1;
                    if self.offset == stride {
                        self.kind = (0..5).min_by_key(|i| self.scores[*i]).unwrap() as u8;
                        self.offset = 0;
                        self.state = FilterState::Emitting;
                    }
                }
                FilterState::Emitting => {
                    if self.offset == 0 { out.push(self.kind); }
                    let x = self.offset;
                    let left = if x >= 4 { cur[x-4] } else { 0 };
                    let above = prev.map_or(0, |p| p[x]);
                    let corner = if x >= 4 { prev.map_or(0, |p| p[x-4]) } else { 0 };
                    let predictor = match self.kind {
                        0 => 0, 1 => left, 2 => above,
                        3 => ((u16::from(left) + u16::from(above)) / 2) as u8,
                        4 => paeth(left, above, corner), _ => unreachable!(),
                    };
                    out.push(cur[x].wrapping_sub(predictor));
                    self.emitted += 1;
                    self.offset += 1;
                    if self.offset == stride {
                        self.row += 1;
                        self.offset = 0;
                        self.scores = [0; 5];
                        self.state = if self.row == height { FilterState::Done } else { FilterState::Scoring };
                    }
                }
                _ => unreachable!(),
            }
            spent += 1;
        }
        Ok(spent)
    }

    fn cancel(&mut self) { self.state = FilterState::Cancelled; }
}
