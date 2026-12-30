fn page_at_indexed(&self, x: f64, y: f64) -> Option<usize> {
    if x.is_nan() || y.is_nan() {
        return None;
    }
    let count = self.viewports.len();
    let rows = if !self.layout.spread {
        count
    } else if self.layout.cover && count > 0 {
        1 + (count - 1).div_ceil(2)
    } else {
        count.div_ceil(2)
    };
    let first = |row: usize| {
        if !self.layout.spread {
            row
        } else if self.layout.cover {
            if row == 0 { 0 } else { 1 + (row - 1) * 2 }
        } else {
            row * 2
        }
    };
    let mut low = 0;
    let mut high = rows;
    while low < high {
        let middle = low + (high - low) / 2;
        let start = first(middle);
        let row = row_of(start, count, self.layout);
        let top = self.viewports[start].top;
        let height = self.viewports[row].iter().map(|viewport| viewport.clip_rect()[3]).fold(0.0, f64::max);
        if top + height < y {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    for index in low..rows {
        let start = first(index);
        if self.viewports[start].top > y {
            break;
        }
        let row = row_of(start, count, self.layout);
        if let Some(offset) = self.viewports[row.clone()].iter().position(|viewport| viewport.contains(x, y)) {
            return Some(row.start + offset);
        }
    }
    None
}
