
/// 🧺️ A vector of plain points whose elements are always ready to retire.
pub struct ReadyPoints(pub Vec<[f64; 2]>);
impl semio_framework_value::retirement::RetireOwned for ReadyPoints {
    type RetirementCursor = <Vec<[f64; 2]> as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::RetireOwned::retirement_seed(self.0) }
    fn retirement_ready(&self) -> bool { true }
    fn retirement_always_ready() -> bool { true }
    fn controlled_retirement_supported() -> bool { <Vec<[f64; 2]> as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
}
#[derive(semio_framework_value::RetireOwned)]
struct RetiringPath { closed: bool, points: ReadyPoints }
struct ReadyPath(semio_s_artifact_bim_model_underlay_kit::paths::Path);
impl semio_framework_value::retirement::RetireOwned for ReadyPath {
    type RetirementCursor = <RetiringPath as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor {
        semio_framework_value::retirement::RetireOwned::retirement_seed(RetiringPath { closed: self.0.closed, points: ReadyPoints(self.0.points) })
    }
    fn retirement_ready(&self) -> bool { true }
    fn retirement_always_ready() -> bool { true }
    fn controlled_retirement_supported() -> bool { <RetiringPath as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
}
macro_rules! ready_queue {
    ($name:ident, $item:ty) => {
        struct $name(std::collections::VecDeque<$item>);
        impl semio_framework_value::retirement::RetireOwned for $name {
            type RetirementCursor = <std::collections::VecDeque<$item> as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
            fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::RetireOwned::retirement_seed(self.0) }
            fn retirement_ready(&self) -> bool { true }
            fn retirement_always_ready() -> bool { true }
            fn controlled_retirement_supported() -> bool { <std::collections::VecDeque<$item> as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported() }
        }
    };
}
ready_queue!(ReadyPaths, ReadyPath);
ready_queue!(ReadyInserts, semio_s_artifact_bim_model_underlay_kit::paths::Insert);
ready_queue!(ReadySections, OwnedSection);

#[derive(semio_framework_value::RetireOwned)]
enum OwnedSection {
    Paths { block: Option<u32>, layer: Option<u32>, style: u32, paths: ReadyPaths },
    Texts { block: Option<u32>, layer: Option<u32>, style: u32, texts: ReadyTexts },
    Inserts(ReadyInserts),
}
impl From<Section> for OwnedSection {
    fn from(section: Section) -> Self {
        match section {
            Section::Paths { block, layer, style, paths } => Self::Paths { block, layer, style, paths: ReadyPaths(paths.into_iter().map(ReadyPath).collect()) },
            Section::Texts { block, layer, style, texts } => Self::Texts { block, layer, style, texts: ReadyTexts(texts.into()) },
            Section::Inserts(inserts) => Self::Inserts(ReadyInserts(inserts.into())),
        }
    }
}


/// 📍️ One incremental drawing event in file coordinates.
pub enum ReplayEvent<'a> {
    Begin { layer: u32, style: u32, text: bool, closed: bool },
    Point([f64; 2]),
    End,
    Stroke(Line<'a>),
}

#[derive(semio_framework_value::RetireOwned)]
struct PathReplay { points: ReadyPoints, layer: u32, style: u32, closed: bool, next: usize, begun: bool, draining: bool }
impl PathReplay {
    fn step(&mut self, visit: &mut dyn FnMut(ReplayEvent<'_>)) -> bool {
        if self.draining { return self.points.0.pop().is_none(); }
        if !self.begun {
            self.begun = true;
            visit(ReplayEvent::Begin { layer: self.layer, style: self.style, text: false, closed: self.closed });
            return false;
        }
        if let Some(point) = self.points.0.get(self.next) {
            self.next += 1;
            visit(ReplayEvent::Point(*point));
            return false;
        }
        visit(ReplayEvent::End);
        self.draining = true;
        false
    }
}

/// 🧵️ One insert replayed a stored point at a time.
#[derive(semio_framework_value::RetireOwned)]
struct InsertReplay { block: u32, layer: u32, style: u32, matrix: [f64; 6], next: usize, point: usize, begun: bool }
impl InsertReplay {
    fn step(&mut self, blocks: &Blocks, layer_styles: &[u32], hidden: &[u32], visit: &mut dyn FnMut(ReplayEvent<'_>)) -> Result<bool, PathError> {
        let Some(paths) = blocks.get(&self.block) else { return Ok(true) };
        let Some(BlockPath(own, raw, closed, text, points)) = paths.get(self.next) else { return Ok(true) };
        if !self.begun {
            let layer = own.unwrap_or(self.layer);
            if hidden.contains(&layer) {
                self.next += 1;
                return Ok(self.next == paths.len());
            }
            let style = style_of(layer_styles, *raw, layer, Some((self.style, self.layer)))?;
            self.begun = true;
            visit(ReplayEvent::Begin { layer, style, text: *text, closed: *closed });
            return Ok(false);
        }
        if let Some(point) = points.get(self.point) {
            let [a, b, c, d, e, f] = self.matrix;
            self.point += 1;
            visit(ReplayEvent::Point([a * point[0] + c * point[1] + e, b * point[0] + d * point[1] + f]));
            return Ok(false);
        }
        visit(ReplayEvent::End);
        self.next += 1;
        self.point = 0;
        self.begun = false;
        Ok(self.next == paths.len())
    }
}

/// 🧩️ Decoded chunk ownership and its replay position.
#[derive(semio_framework_value::RetireOwned)]
pub struct ChunkReplay {
    sections: ReadySections,
    active: Option<OwnedSection>,
    text: Option<TextReplay>,
    path: Option<PathReplay>,
    insert: Option<InsertReplay>,
}
impl ChunkReplay {
    /// 🌱️ Retains each decoded section in its original order.
    pub fn new(sections: Vec<Section>) -> Self {
        Self { sections: ReadySections(sections.into_iter().map(OwnedSection::from).collect()), active: None, text: None, path: None, insert: None }
    }

    /// 👣️ Processes one section transition, path point, text character or stroke, or insert transition.
    pub fn step(&mut self, blocks: &mut Blocks, layer_styles: &[u32], hidden: &[u32], visit: &mut dyn FnMut(ReplayEvent<'_>)) -> Result<bool, PathError> {
        if self.active.is_none() {
            self.active = self.sections.0.pop_front();
            if let Some(OwnedSection::Paths { block: Some(id), paths, .. }) = &self.active {
                if paths.0.is_empty() { blocks.entry(*id).or_default(); }
            }
            return Ok(self.active.is_none());
        }
        match self.active.as_mut().unwrap() {
            OwnedSection::Paths { block, layer, style, paths } => {
                if let Some(path) = self.path.as_mut() {
                    if path.step(visit) { self.path = None; }
                } else if let Some(path) = paths.0.pop_front() {
                    if let Some(id) = *block {
                        blocks.entry(id).or_default().push(BlockPath(*layer, *style, path.0.closed, false, path.0.points));
                    } else {
                        let layer = layer.unwrap_or(0);
                        let is_hidden = hidden.contains(&layer);
                        let resolved = if is_hidden { 0 } else { style_of(layer_styles, *style, layer, None)? };
                        self.path = Some(PathReplay { points: ReadyPoints(path.0.points), layer, style: resolved, closed: path.0.closed, next: 0, begun: false, draining: is_hidden });
                    }
                } else { self.active = None; }
            }
            OwnedSection::Texts { block, layer, style, texts } => {
                if self.text.is_none() {
                    let actual_layer = layer.unwrap_or(0);
                    let is_hidden = block.is_none() && hidden.contains(&actual_layer);
                    let resolved = if block.is_some() || is_hidden { 0 } else { style_of(layer_styles, *style, actual_layer, None)? };
                    if let Some(id) = *block { blocks.entry(id).or_default(); }
                    self.text = Some(TextReplay { texts: ReadyTexts(std::mem::take(&mut texts.0)), cursor: Default::default(), layer: actual_layer, style: resolved, hidden: is_hidden });
                    return Ok(false);
                }
                let done = if let Some(id) = *block {
                    self.text.as_mut().unwrap().step(&mut |line| blocks.entry(id).or_default().push(BlockPath(*layer, *style, false, true, line.points.to_vec())))
                } else {
                    self.text.as_mut().unwrap().step(&mut |line| visit(ReplayEvent::Stroke(line)))
                };
                if done { self.text = None; self.active = None; }
            }
            OwnedSection::Inserts(inserts) => {
                if let Some(replay) = self.insert.as_mut() {
                    if replay.step(blocks, layer_styles, hidden, visit)? { self.insert = None; }
                } else if let Some(insert) = inserts.0.pop_front() {
                    self.insert = Some(InsertReplay { block: insert.block, layer: insert.layer, style: insert.style, matrix: insert.matrix, next: 0, point: 0, begun: false });
                } else { self.active = None; }
            }
        }
        Ok(false)
    }
}
