const WORD_TRACE_CELLS_PER_SLICE: usize = 65_536;

struct WordTrace {
    transposed: bool,
    rows_left: usize,
    trace: Vec<Direction>,
    previous: Vec<u32>,
    next: Vec<u32>,
    keys: Option<(Vec<u32>, Vec<u32>)>,
}

impl WordTrace {
    fn new(old: &[Word], new: &[Word]) -> Option<Self> {
        let count = old.len().checked_mul(new.len())?;
        if count == 0 || count > MAXIMUM_CELLS { return None; }
        let transposed = new.len() > old.len();
        let (rows, columns) = if transposed { (new, old) } else { (old, new) };
        let width = columns.len() + 1;
        let mut trace = Vec::new();
        let mut previous = Vec::new();
        let mut next = Vec::new();
        trace.try_reserve_exact(count).ok()?;
        previous.try_reserve_exact(width).ok()?;
        next.try_reserve_exact(width).ok()?;
        previous.resize(width, 0u32);
        next.resize(width, 0u32);
        let keys = (columns.len() >= 16).then(|| Self::keys(rows, columns)).flatten();
        Some(Self { transposed, rows_left: rows.len(), trace, previous, next, keys })
    }

    fn keys(rows: &[Word], columns: &[Word]) -> Option<(Vec<u32>, Vec<u32>)> {
        let (dict, column_keys) = word_keys(columns)?;
        let mut row_keys = Vec::new();
        row_keys.try_reserve_exact(rows.len()).ok()?;
        row_keys.extend(rows.iter().map(|word| dict.get(word.text.as_str()).copied().unwrap_or_default()));
        Some((row_keys, column_keys))
    }

    fn advance(&mut self, old: &[Word], new: &[Word], maximum_rows: usize) -> bool {
        let (rows, columns) = if self.transposed { (new, old) } else { (old, new) };
        debug_assert_eq!(columns.len() + 1, self.previous.len());
        let next_row = self.rows_left.saturating_sub(maximum_rows);
        for at in (next_row..self.rows_left).rev() {
            let row = &rows[at];
            for (column, word) in columns.iter().enumerate().rev() {
                let below = self.previous[column];
                let beside = self.next[column + 1];
                let (remove, add) = if self.transposed { (beside, below) } else { (below, beside) };
                let equal = self.keys.as_ref().map_or_else(
                    || row.text == word.text,
                    |(row_keys, column_keys)| row_keys[at] == column_keys[column],
                );
                let (score, direction) = if equal {
                    (self.previous[column + 1] + 1, Direction::Pair)
                } else if remove >= add {
                    (remove, Direction::Remove)
                } else {
                    (add, Direction::Add)
                };
                self.next[column] = score;
                self.trace.push(direction);
            }
            std::mem::swap(&mut self.previous, &mut self.next);
        }
        self.rows_left = next_row;
        next_row == 0
    }

    fn slice(&mut self, old: &[Word], new: &[Word]) -> bool {
        self.advance(old, new, WORD_TRACE_CELLS_PER_SLICE / (self.previous.len() - 1))
    }

    fn finish(self) -> (Vec<Direction>, bool) {
        debug_assert_eq!(self.rows_left, 0);
        (self.trace, self.transposed)
    }
}
