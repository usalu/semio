//! 🧵️ Constant-space column and thread flow driven by actual paragraph source consumption.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowRect { pub x: f64, pub y: f64, pub width: f64, pub height: f64 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowBounds { pub x: f64, pub y: f64, pub width: f64, pub height: f64, pub rotation: f64 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowFrame { pub page_index: usize, pub frame_index: usize, pub parent: bool, pub story_index: usize, pub next: Option<usize>, pub columns: u32, pub gutter: f64, pub bounds: FlowBounds, pub inset: FlowRect }
/// 🚧️ The four corners of a frame text flows around, in the unturned layout space of the text frame.
pub type FlowObstacle = [[f64; 2]; 4];
/// 📏️ The narrowest gap beside an obstacle that takes text, in line heights.
const NARROWEST_GAP: f64 = 3.0;
/// ↔️ The horizontal extent of a convex obstacle within the lines from `top` to `bottom`, if it reaches into them.
fn obstacle_span(quad: &FlowObstacle, top: f64, bottom: f64) -> Option<[f64; 2]> {
    let (top, bottom) = (top + 1e-6, bottom - 1e-6);
    let mut span = [f64::INFINITY, f64::NEG_INFINITY];
    for at in 0..4 {
        let (a, b) = (quad[at], quad[(at + 1) % 4]);
        let mut take = |x: f64| span = [span[0].min(x), span[1].max(x)];
        if a[1] > top && a[1] < bottom { take(a[0]); }
        for edge in [top, bottom] {
            if (a[1] - edge) * (b[1] - edge) < 0.0 { take(a[0] + (b[0] - a[0]) * (edge - a[1]) / (b[1] - a[1])); }
        }
    }
    (span[0] < span[1]).then_some(span)
}
/// 🪟️ Where the next slot search of a wrapped column starts: a line and the left edge still free on it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WrapPosition { pub line: u32, pub x: f64 }
/// 🧩️ The next rectangle of `column` free of obstacles at or after `from`, in reading order: line by line, left to right.
/// Lines no obstacle reaches into are joined into one full-width rectangle. `None` once the column is used up.
pub fn wrap_slot(column: FlowRect, line: f64, count: usize, obstacle: impl Fn(usize) -> Option<FlowObstacle>, from: WrapPosition) -> Option<(FlowRect, WrapPosition)> {
    let lines = (column.height / line + 1e-9).floor() as u32;
    let (left, right) = (column.x, column.x + column.width);
    let span = |row: u32, at: usize| obstacle(at).and_then(|quad| obstacle_span(&quad, column.y + f64::from(row) * line, column.y + f64::from(row + 1) * line)).filter(|span| span[1] > left && span[0] < right);
    let clear = |row: u32| (0..count).all(|at| span(row, at).is_none());
    let mut position = from;
    while position.line < lines {
        let row = position.line;
        let y = column.y + f64::from(row) * line;
        if clear(row) {
            let mut end = row + 1;
            while end < lines && clear(end) { end += 1; }
            return Some((FlowRect { x: left, y, width: column.width, height: f64::from(end - row) * line }, WrapPosition { line: end, x: left }));
        }
        let mut start = position.x.max(left);
        while start < right {
            let mut blocked = None;
            let mut end = right;
            for at in 0..count {
                let Some([from, to]) = span(row, at) else { continue };
                if from <= start && to > start { blocked = Some(blocked.map_or(to, |edge: f64| edge.max(to))); }
                else if from > start { end = end.min(from); }
            }
            if let Some(edge) = blocked { start = edge; continue; }
            if end - start >= line * NARROWEST_GAP { return Some((FlowRect { x: start, y, width: end - start, height: line }, WrapPosition { line: row, x: end })); }
            start = end;
        }
        position = WrapPosition { line: row + 1, x: left };
    }
    None
}
/// 📚️ Immutable random access over admitted scalar metadata; implementations retain their own paged owners.
pub trait FlowFrameSource {
    fn len(&self) -> usize;
    fn get(&self, index: usize) -> Option<FlowFrame>;
    fn is_empty(&self) -> bool { self.len() == 0 }
    /// 📏️ The line height the wrapped slots of the frame at `index` are cut to.
    fn line_height(&self, _index: usize) -> f64 { 0.0 }
    /// 🔢️ How many rows [`Self::obstacle`] answers for the frame at `index`; none for a frame that does not wrap.
    fn obstacle_count(&self, _index: usize) -> usize { 0 }
    /// 🚧️ The obstacle in row `at` of the frame at `index`, `None` for a row that does not stand in its way.
    fn obstacle(&self, _index: usize, _at: usize) -> Option<FlowObstacle> { None }
}
impl FlowFrameSource for [FlowFrame] {
    fn len(&self) -> usize { <[FlowFrame]>::len(self) }
    fn get(&self, index: usize) -> Option<FlowFrame> { <[FlowFrame]>::get(self,index).copied() }
}
#[derive(Clone, Copy)]
pub struct FlowFrameContext { pub page_index: usize, pub frame_index: usize, pub parent: bool, pub story_index: usize, pub next: Option<usize>, pub gutter: f64 }
/// 🧭️ Projects one resolved canonical text frame after stable story and thread addresses are admitted.
pub fn flow_frame_from_model(frame: &semio_s_artifact_layout_layout_model::Frame, context: FlowFrameContext) -> Result<FlowFrame, &'static str> {
    let semio_s_artifact_layout_layout_model::Frame::Text { bounds:b,inset:i,columns,.. } = frame else { return Err("layout.flow.text-frame"); };
    let value = FlowFrame { page_index:context.page_index,frame_index:context.frame_index,parent:context.parent,story_index:context.story_index,next:context.next,gutter:context.gutter,columns:*columns,bounds:FlowBounds{x:b.x,y:b.y,width:b.width,height:b.height,rotation:b.rotation},inset:FlowRect{x:i.x,y:i.y,width:i.width,height:i.height} };
    value.validate()?; Ok(value)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowRegion { pub frame: usize, pub page_index: usize, pub frame_index: usize, pub parent: bool, pub story_index: usize, pub column: u32, pub start: usize, pub end: usize, pub rect: FlowRect, pub rotation: f64, pub center: [f64; 2] }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FlowStep { Progress, Region(FlowRegion), Done, Overset, Cancelled }
#[derive(Clone, Copy)]
enum Terminal { Done, Overset, Cancelled }
impl Terminal { fn step(self) -> FlowStep { match self { Self::Done => FlowStep::Done, Self::Overset => FlowStep::Overset, Self::Cancelled => FlowStep::Cancelled } } }
#[derive(Clone, Copy)]
pub struct TextFlowCursor {
    frame: usize, column: u32, columns: u32, next_frame: Option<usize>, start: usize, entered: bool, visits: usize, story: Option<usize>,
    source: Option<(usize, usize)>, pending: Option<FlowRegion>, terminal: Option<Terminal>,
    wrap: WrapPosition, wrapped: Option<WrapPosition>,
}
semio_framework_value::artifact_retire_leaf!(TextFlowCursor);
impl FlowFrame {
    fn validate(self) -> Result<(), &'static str> {
        let b = self.bounds; let i = self.inset;
        if [self.page_index, self.frame_index, self.story_index].into_iter().any(|at| at > u32::MAX as usize) || self.next.is_some_and(|at| at > u32::MAX as usize) || self.columns == 0 || ![self.gutter,b.x,b.y,b.width,b.height,b.rotation,i.x,i.y,i.width,i.height].into_iter().all(f64::is_finite) || [self.gutter,b.width,b.height,i.width,i.height].into_iter().any(|value| value < 0.0) { return Err("layout.flow.frame"); }
        Ok(())
    }
}
impl TextFlowCursor {
    /// 🧭️ Starts one independent thread head; source/frame owners remain with the original immutable caller.
    pub fn new(head: usize, start: usize) -> Result<Self, &'static str> {
        if head > u32::MAX as usize || start > u32::MAX as usize { return Err("layout.flow.address"); }
        Ok(Self { frame: head, column: 0, columns: 0, next_frame: None, start, entered: false, visits: 0, story: None, source: None, pending: None, terminal: None, wrap: WrapPosition::default(), wrapped: None })
    }
    fn finish(&mut self, terminal: Terminal) -> FlowStep { self.terminal = Some(terminal); self.source = None; self.pending = None; terminal.step() }
    fn next(&mut self, next: Option<usize>) -> FlowStep { self.column = 0; self.wrap = WrapPosition::default(); self.entered = false; match next { Some(frame) => { self.frame = frame; FlowStep::Progress }, None => self.finish(Terminal::Overset) } }
    /// 👣️ Visits at most one frame or column; a pending region waits for its paragraph feedback.
    pub fn advance(&mut self, frames: &[FlowFrame], text: &str, grant: u32) -> Result<FlowStep, &'static str> {
        self.advance_source(frames,text,grant)
    }
    /// 📇️ Resolves one scalar row without flattening its retained paged metadata owner.
    pub fn advance_source<S: FlowFrameSource + ?Sized>(&mut self, frames: &S, text: &str, grant: u32) -> Result<FlowStep, &'static str> {
        if let Some(terminal) = self.terminal { return Ok(terminal.step()); }
        if grant == 0 { return Ok(FlowStep::Progress); }
        let source = (text.as_ptr() as usize, text.len());
        if self.source.is_some_and(|admitted| admitted != source) { return Err("layout.flow.stale-source"); }
        if text.len() > u32::MAX as usize || !text.is_char_boundary(self.start) { return Err("layout.flow.source-boundary"); }
        if self.start == text.len() { return Ok(self.finish(Terminal::Done)); }
        self.source = Some(source);
        if let Some(region) = self.pending { return Ok(FlowStep::Region(region)); }
        if frames.len() as u128 > u128::from(u32::MAX)+1 { return Err("layout.flow.source-length"); }
        let frame = frames.get(self.frame).ok_or("layout.flow.frame-missing")?; frame.validate()?;
        self.columns = frame.columns; self.next_frame = frame.next;
        if !self.entered {
            if self.visits >= frames.len() { return Err("layout.flow.cycle"); }
            if self.story.is_some_and(|story| story != frame.story_index) { return Err("layout.flow.story"); }
            self.story = Some(frame.story_index); self.visits += 1; self.entered = true;
        }
        let b = frame.bounds; let i = frame.inset;
        let left = i.x.max(0.0); let top = i.y.max(0.0); let right = b.width.min(i.x + i.width); let bottom = b.height.min(i.y + i.height);
        let width = (right-left-frame.gutter*f64::from(frame.columns-1))/f64::from(frame.columns); let height = bottom-top;
        if !width.is_finite() || !height.is_finite() { return Err("layout.flow.geometry"); }
        if width <= 0.0 || height <= 0.0 { return Ok(self.next(frame.next)); }
        let mut rect = FlowRect { x: b.x+left+f64::from(self.column)*(width+frame.gutter), y: b.y+top, width, height }; let center = [b.x+b.width*0.5,b.y+b.height*0.5];
        if ![rect.x,rect.y,center[0],center[1]].into_iter().all(f64::is_finite) { return Err("layout.flow.geometry"); }
        let (count, line) = (frames.obstacle_count(self.frame), frames.line_height(self.frame));
        let reaches = line > 0.0 && (0..count).any(|at| frames.obstacle(self.frame, at).and_then(|quad| obstacle_span(&quad, rect.y, rect.y + rect.height)).is_some_and(|span| span[1] > rect.x && span[0] < rect.x + rect.width));
        self.wrapped = None;
        if reaches {
            let Some((slot, after)) = wrap_slot(rect, line, count, |at| frames.obstacle(self.frame, at), self.wrap) else { self.column_done(); return Ok(self.terminal.map_or(FlowStep::Progress, Terminal::step)); };
            rect = slot;
            self.wrapped = Some(after);
        }
        let region = FlowRegion { frame: self.frame, page_index: frame.page_index, frame_index: frame.frame_index, parent: frame.parent, story_index: frame.story_index, column: self.column, start: self.start, end: text.len(), rect, rotation: b.rotation, center };
        self.pending = Some(region); Ok(FlowStep::Region(region))
    }
    /// ✂️ Advances only to the actual consumed UTF-8 boundary, retaining rejected feedback atomically.
    pub fn accept(&mut self, text: &str, end: usize) -> Result<(), &'static str> {
        let region = self.pending.ok_or("layout.flow.feedback")?;
        if self.source != Some((text.as_ptr() as usize,text.len())) || !text.is_char_boundary(end) || end < region.start || end > region.end { return Err("layout.flow.feedback"); }
        self.pending = None; self.start = end;
        if end == text.len() { self.finish(Terminal::Done); return Ok(()); }
        match self.wrapped.take() { Some(after) => self.wrap = after, None => self.column_done() }
        Ok(())
    }
    fn column_done(&mut self) { self.column += 1; self.wrap = WrapPosition::default(); if self.column >= self.columns { self.next(self.next_frame); } }
    pub fn cancel(&mut self) { if self.terminal.is_none() { self.finish(Terminal::Cancelled); } }
    pub fn terminal_is_empty(&self) -> bool { self.terminal.is_some() && self.source.is_none() && self.pending.is_none() }
}


#[path="📇️projection/🦀️.rs"]
pub mod projection;
