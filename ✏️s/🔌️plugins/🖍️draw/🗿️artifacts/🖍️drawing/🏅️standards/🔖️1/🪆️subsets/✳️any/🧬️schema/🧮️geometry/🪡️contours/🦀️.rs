//! 🪡️ Contour-level path surgery: scissors, nearest-endpoint joining, compound paths.
use semio_s_artifact_draw_drawing_model::PathSegment;

/// 🧵️ One subpath as its start anchor and the edges leaving it in order.
#[derive(Clone, Debug, PartialEq)]
pub struct Contour {
    pub start: [f64; 2],
    pub edges: Vec<PathSegment>,
    pub closed: bool,
}

fn end(segment: &PathSegment) -> Option<[f64; 2]> {
    match segment {
        PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Quad { to, .. } | PathSegment::Cubic { to, .. } | PathSegment::Arc { to, .. } => Some(*to),
        PathSegment::Close => None,
    }
}

impl Contour {
    /// 🏁️ The last anchor of the authored edges.
    pub fn tail(&self) -> [f64; 2] {
        self.edges.last().and_then(end).unwrap_or(self.start)
    }

    /// 🧾️ Authored segments of this subpath.
    pub fn segments(&self) -> Vec<PathSegment> {
        let mut output = vec![PathSegment::Move { to: self.start }];
        output.extend(self.edges.iter().cloned());
        if self.closed { output.push(PathSegment::Close); }
        output
    }

    fn reversed(&self) -> Self {
        let mut edges = Vec::with_capacity(self.edges.len());
        for index in (0..self.edges.len()).rev() {
            let to = if index == 0 { self.start } else { end(&self.edges[index - 1]).unwrap_or(self.start) };
            edges.push(match self.edges[index] {
                PathSegment::Quad { ctrl, .. } => PathSegment::Quad { ctrl, to },
                PathSegment::Cubic { ctrl1, ctrl2, .. } => PathSegment::Cubic { ctrl1: ctrl2, ctrl2: ctrl1, to },
                PathSegment::Arc { rx, ry, rotation, large_arc, sweep, .. } => PathSegment::Arc { rx, ry, rotation, large_arc, sweep: !sweep, to },
                _ => PathSegment::Line { to },
            });
        }
        Self { start: self.tail(), edges, closed: self.closed }
    }
}

/// ✂️ Splits authored segments into subpaths.
pub fn contours(segments: &[PathSegment]) -> Result<Vec<Contour>, &'static str> {
    let mut output: Vec<Contour> = Vec::new();
    let mut open = false;
    for segment in segments {
        match segment {
            PathSegment::Move { to } => {
                output.push(Contour { start: *to, edges: Vec::new(), closed: false });
                open = true;
            }
            _ if !open => return Err("drawing.path.contour-start"),
            PathSegment::Close => {
                output.last_mut().ok_or("drawing.path.contour-start")?.closed = true;
                open = false;
            }
            other => output.last_mut().ok_or("drawing.path.contour-start")?.edges.push(other.clone()),
        }
    }
    Ok(output)
}

/// 🔗️ Concatenates subpaths into one segment list.
pub fn assemble(contours: &[Contour]) -> Vec<PathSegment> {
    contours.iter().flat_map(Contour::segments).collect()
}

/// 🚪️ Whether every drawn subpath is closed (`Some(true)`), every one is open (`Some(false)`) or they mix (`None`).
pub fn closedness(segments: &[PathSegment]) -> Result<Option<bool>, &'static str> {
    let drawn = contours(segments)?.into_iter().filter(|contour| !contour.edges.is_empty()).map(|contour| contour.closed).collect::<Vec<_>>();
    let Some(first) = drawn.first().copied() else { return Err("drawing.path.no-edges"); };
    Ok(drawn.iter().all(|closed| *closed == first).then_some(first))
}

/// ✂️ Cuts at the anchors ending the given segment indices; answers the path keeping the first piece and every further piece.
pub fn cut(segments: &[PathSegment], anchors: &[usize]) -> Result<(Vec<PathSegment>, Vec<Vec<PathSegment>>), &'static str> {
    if anchors.is_empty() { return Err("drawing.path.select-an-anchor-to-cut"); }
    let wanted = anchors.iter().copied().collect::<std::collections::BTreeSet<_>>();
    let mut matched = 0;
    let mut at = 0;
    let mut kept = Vec::new();
    let mut extra = Vec::new();
    for contour in contours(segments)? {
        let first = at;
        at += 1 + contour.edges.len() + usize::from(contour.closed);
        let count = contour.edges.len();
        let local = wanted.range(first..first + count + 1).map(|index| index - first).collect::<Vec<_>>();
        matched += local.len();
        if local.is_empty() {
            kept.extend(contour.segments());
            continue;
        }
        let mut edges = contour.edges.clone();
        if contour.closed && contour.tail() != contour.start { edges.push(PathSegment::Line { to: contour.start }); }
        let total = edges.len();
        if total == 0 { return Err("drawing.path.cut-edges"); }
        let start_of = |anchor: usize| if anchor == 0 { contour.start } else { end(&edges[anchor - 1]).unwrap_or(contour.start) };
        let piece = |from: usize, length: usize| Contour { start: start_of(from), edges: (0..length).map(|step| edges[(from + step) % total].clone()).collect(), closed: false }.segments();
        let pieces = if contour.closed {
            let cuts = local.iter().map(|anchor| anchor % total).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>();
            (0..cuts.len()).map(|index| {
                let length = (cuts[(index + 1) % cuts.len()] + total - cuts[index]) % total;
                piece(cuts[index], if length == 0 { total } else { length })
            }).collect::<Vec<_>>()
        } else {
            if local.iter().any(|anchor| *anchor == 0 || *anchor >= total) { return Err("drawing.path.cut-inner"); }
            let mut bounds = vec![0];
            bounds.extend(local.iter().copied());
            bounds.push(total);
            bounds.windows(2).map(|pair| piece(pair[0], pair[1] - pair[0])).collect()
        };
        let mut pieces = pieces.into_iter();
        kept.extend(pieces.next().unwrap_or_default());
        extra.extend(pieces);
    }
    if matched != wanted.len() { return Err("drawing.path.missing-path-node"); }
    Ok((kept, extra))
}

/// 🤝️ Joins open subpaths into one by repeatedly connecting the two nearest endpoints.
pub fn join(paths: &[Vec<PathSegment>]) -> Result<Vec<PathSegment>, &'static str> {
    let mut chains = Vec::new();
    for path in paths {
        for contour in contours(path)? {
            if contour.edges.is_empty() { continue; }
            if contour.closed { return Err("drawing.path.join-needs-open-paths"); }
            chains.push(contour);
        }
    }
    if chains.len() < 2 { return Err("drawing.path.select-at-least-two-open-paths-to-join"); }
    if chains.len() > 256 { return Err("drawing.path.join-many"); }
    while chains.len() > 1 {
        let mut best: Option<(f64, usize, usize, bool, bool)> = None;
        for first in 0..chains.len() {
            for second in first + 1..chains.len() {
                for (from_tail, to_head) in [(true, true), (true, false), (false, true), (false, false)] {
                    let a = if from_tail { chains[first].tail() } else { chains[first].start };
                    let b = if to_head { chains[second].start } else { chains[second].tail() };
                    let distance = (a[0] - b[0]).hypot(a[1] - b[1]);
                    if best.is_none_or(|(previous, ..)| distance < previous) { best = Some((distance, first, second, from_tail, to_head)); }
                }
            }
        }
        let (_, first, second, from_tail, to_head) = best.ok_or("drawing.path.select-at-least-two-open-paths-to-join")?;
        let other = chains.remove(second);
        let other = if to_head { other } else { other.reversed() };
        let chain = &mut chains[first];
        if !from_tail { *chain = chain.reversed(); }
        if chain.tail() != other.start { chain.edges.push(PathSegment::Line { to: other.start }); }
        chain.edges.extend(other.edges);
    }
    Ok(assemble(&chains))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
