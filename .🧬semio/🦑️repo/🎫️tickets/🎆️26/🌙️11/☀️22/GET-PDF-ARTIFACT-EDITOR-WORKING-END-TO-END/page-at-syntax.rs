use std::ops::Range;
#[derive(Clone,Copy)] struct PageLayout;
struct PageViewport;
impl PageViewport { fn clip_rect(&self)->[f64;4]{[0.0;4]} fn contains(&self,_x:f64,_y:f64)->bool{false} }
fn row_of(_page:usize,_count:usize,_layout:PageLayout)->Range<usize>{0..0}
struct PageSheet { layout:PageLayout, viewports:Vec<PageViewport>, ordered_rows:bool }
impl PageSheet {
    pub fn page_at(&self, x: f64, y: f64) -> Option<usize> {
        if !self.ordered_rows || !x.is_finite() || !y.is_finite() {
            return self.viewports.iter().position(|viewport| viewport.contains(x, y));
        }
        let end = self.viewports.partition_point(|viewport| viewport.clip_rect()[1] <= y);
        if end == 0 { return None; }
        let row = row_of(end - 1, self.viewports.len(), self.layout);
        self.viewports[row.clone()].iter().position(|viewport| viewport.contains(x, y)).map(|offset| row.start + offset)
    }

    fn ordered_rows(viewports: &[PageViewport], layout: PageLayout) -> bool {
        let mut start = 0;
        let mut previous_bottom = None;
        while start < viewports.len() {
            let row = row_of(start, viewports.len(), layout);
            let mut bottom = f64::NEG_INFINITY;
            let mut top = None;
            let mut previous_x: Option<(f64, f64)> = None;
            for viewport in &viewports[row.clone()] {
                let [left, y, width, height] = viewport.clip_rect();
                let right = left + width;
                let end = y + height;
                if ![left, y, width, height, right, end].iter().all(|v| v.is_finite())
                    || width <= 0.0 || height <= 0.0 || right <= left || end <= y
                    || top.is_some_and(|expected| expected != y)
                    || previous_bottom.is_some_and(|previous| y <= previous)
                    || previous_x.is_some_and(|(first, last)| left <= last && right >= first) {
                    return false;
                }
                top = Some(y);
                bottom = bottom.max(end);
                previous_x = Some((left, right));
            }
            previous_bottom = Some(bottom);
            start = row.end;
        }
        true
    }

}
