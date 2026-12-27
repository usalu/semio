//! 🧵️ The start-offset handle of a text on a path: the sampled baseline, the point the offset names and the drag along it.
use semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::typography::MAX_TEXT_EXTENT;
use semio_s_artifact_draw_drawing_model::text_path::{measure_vertex, point_at, DrawingTextPath, DrawingTextPathSide};
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, PathSegment};

/// 📐️ Vertices one segment of a referenced path is sampled into, and vertex `at`: its point, the curve's direction there and whether it adds no length (every segment opens on its own vertex, so a corner keeps both directions).
pub fn path_pieces(segment:&PathSegment,pen:[f64;2],start:[f64;2],at:usize)->(usize,[f64;2],[f64;2],bool){
 const STEPS:usize=32;
 let bezier=|[a,b,c,d]:[[f64;2];4],t:f64|->([f64;2],[f64;2]){
  let(m,u)=(1.0-t,t.clamp(1e-6,1.0-1e-6));let n=1.0-u;
  (std::array::from_fn(|i|m*m*m*a[i]+3.0*m*m*t*b[i]+3.0*m*t*t*c[i]+t*t*t*d[i]),std::array::from_fn(|i|3.0*n*n*(b[i]-a[i])+6.0*n*u*(c[i]-b[i])+3.0*u*u*(d[i]-c[i])))
 };
 let straight=|to:[f64;2]|(2,if at==0{pen}else{to},[to[0]-pen[0],to[1]-pen[1]],at==0);
 let curve=|controls:[[f64;2];4],curves:usize,index:usize|{let(point,tangent)=bezier(controls,(at-index*STEPS) as f64/STEPS as f64);(curves*STEPS+1,point,tangent,at==0)};
 let index=at.saturating_sub(1)/STEPS;
 match segment{
  PathSegment::Move{to}=>(1,*to,[0.0;2],true),
  PathSegment::Line{to}=>straight(*to),
  PathSegment::Close=>straight(start),
  PathSegment::Quad{ctrl,to}=>curve([pen,std::array::from_fn(|i|pen[i]+(ctrl[i]-pen[i])*2.0/3.0),std::array::from_fn(|i|to[i]+(ctrl[i]-to[i])*2.0/3.0),*to],1,0),
  PathSegment::Cubic{ctrl1,ctrl2,to}=>curve([pen,*ctrl1,*ctrl2,*to],1,0),
  PathSegment::Arc{to,..}=>{
   let curves=crate::flatten_curve_segments(&[PathSegment::Move{to:pen},segment.clone()]);
   let mut from=pen;
   for(at_curve,piece)in curves.iter().skip(1).enumerate(){match piece{PathSegment::Cubic{ctrl1,ctrl2,to}=>{if at_curve==index{return curve([from,*ctrl1,*ctrl2,*to],curves.len()-1,index);}from=*to;},_=>break}}
   straight(*to)
  }
 }
}

/// 📏️ Where the sampling of a referenced path stands.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PathCursor { pen: [f64; 2], start: [f64; 2], segment: usize, vertex: usize }

/// 📏️ Extends `line` by at most `vertices` vertices of `segments` seen through `matrix`; `true` once the path is sampled.
pub fn sample_path(line: &mut Vec<[f64; 5]>, cursor: &mut PathCursor, segments: &[PathSegment], matrix: [f64; 6], vertices: usize) -> bool {
    let [a, b, c, d, ..] = matrix;
    for _ in 0..vertices {
        let Some(segment) = segments.get(cursor.segment) else { return true };
        let (pieces, to, [dx, dy], jump) = path_pieces(segment, cursor.pen, cursor.start, cursor.vertex);
        let vertex = measure_vertex(line, moved(matrix, to), jump, [a * dx + c * dy, b * dx + d * dy]);
        line.push(vertex);
        cursor.vertex += 1;
        if cursor.vertex >= pieces {
            cursor.pen = if matches!(segment, PathSegment::Close) { cursor.start } else { to };
            if matches!(segment, PathSegment::Move { .. }) { cursor.start = to; }
            (cursor.vertex, cursor.segment) = (0, cursor.segment + 1);
        }
    }
    cursor.segment >= segments.len()
}

/// 📏️ A whole referenced path sampled through `matrix` into `[x, y, length, tx, ty]` vertices.
pub fn measure_path(segments: &[PathSegment], matrix: [f64; 6]) -> Vec<[f64; 5]> {
    let (mut line, mut cursor) = (Vec::new(), PathCursor::default());
    sample_path(&mut line, &mut cursor, segments, matrix, usize::MAX);
    line
}

fn moved([a, b, c, d, x, y]: [f64; 6], [px, py]: [f64; 2]) -> [f64; 2] {
    [a * px + c * py + x, b * px + d * py + y]
}

/// 📍️ The point the start offset names, held inside the path's ends.
pub fn offset_point(line: &[[f64; 5]], path: &DrawingTextPath) -> Option<[f64; 2]> {
    let total = line.last()?[2];
    let at = match path.side { DrawingTextPathSide::Left => path.start_offset, DrawingTextPathSide::Right => total - path.start_offset };
    point_at(line, at.clamp(0.0, total)).map(|(point, _)| point)
}

/// 🧲️ The arc length of the point of the path nearest to `point`.
pub fn nearest_arc(line: &[[f64; 5]], point: [f64; 2]) -> Option<f64> {
    line.windows(2).filter(|pair| pair[1][2] > pair[0][2]).map(|pair| {
        let (from, to) = (pair[0], pair[1]);
        let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
        let t = (((point[0] - from[0]) * dx + (point[1] - from[1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        ((point[0] - from[0] - dx * t).hypot(point[1] - from[1] - dy * t), from[2] + (to[2] - from[2]) * t)
    }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|found| found.1)
}

/// ↔️ The reference of a text after its offset handle is dragged from `start` to `cursor`, both in the text's coordinates.
pub fn drag_offset(line: &[[f64; 5]], path: &DrawingTextPath, start: [f64; 2], cursor: [f64; 2]) -> Option<DrawingTextPath> {
    let travel = nearest_arc(line, cursor)? - nearest_arc(line, start)?;
    let travel = match path.side { DrawingTextPathSide::Left => travel, DrawingTextPathSide::Right => -travel };
    let mut path = path.clone();
    path.start_offset = (path.start_offset + travel).clamp(-MAX_TEXT_EXTENT, MAX_TEXT_EXTENT);
    Some(path)
}

/// 🧵️ The baseline of one editable text on a path: the measured path in the text's coordinates and the text's placement.
#[derive(Clone, Debug, PartialEq)]
pub struct TextPathBaseline {
    pub line: Vec<[f64; 5]>,
    pub matrix: [f64; 6],
    pub inverse: [f64; 6],
    pub path: DrawingTextPath,
}

/// ⏳️ A baseline still being sampled, a bounded number of vertices per step.
#[derive(Clone, Debug, PartialEq)]
pub struct TextPathPreparation {
    pub layer_id: String,
    segments: Vec<PathSegment>,
    relative: [f64; 6],
    cursor: PathCursor,
    baseline: TextPathBaseline,
}

impl TextPathPreparation {
    /// 🔎️ Finds the text `id` and its path; `None` when the text is locked, hidden, not on a path or its path is gone.
    pub fn new(document: &DrawingSnapshot, id: &str) -> Option<Self> {
        let text = crate::drawing_placed_layers(document, &[semio_framework_value::paged::PagedUtf8::<{ usize::MAX }>::from(id)]).into_iter().next().filter(|placed| placed.editable)?;
        let DrawingLayerNode::Text(body) = text.layer else { return None };
        let path = body.path.clone()?;
        let guide = crate::drawing_placed_layers(document, std::slice::from_ref(&path.layer_id)).into_iter().next()?;
        let (segments, base): (Vec<PathSegment>, _) = match guide.layer {
            DrawingLayerNode::Path(layer) => (layer.segments.iter().cloned().collect(), &layer.base),
            DrawingLayerNode::Shape(layer) => ((0..).map_while(|at| crate::shape_path_segment(layer, at)).collect(), &layer.base),
            _ => return None,
        };
        if segments.is_empty() || segments.len() > 4096 { return None; }
        let matrix = crate::multiply(text.parent, drawing_transform_to_matrix(&body.base.transform));
        let inverse = crate::inverse(matrix)?;
        let relative = crate::multiply(inverse, crate::multiply(guide.parent, drawing_transform_to_matrix(&base.transform)));
        Some(Self { layer_id: id.to_string(), segments, relative, cursor: PathCursor::default(), baseline: TextPathBaseline { line: Vec::new(), matrix, inverse, path } })
    }

    /// 👣️ Samples at most `vertices` further vertices; `true` once the baseline is complete.
    pub fn advance(&mut self, vertices: usize) -> bool {
        sample_path(&mut self.baseline.line, &mut self.cursor, &self.segments, self.relative, vertices)
    }

    /// 🏁️ The sampled baseline.
    pub fn finish(self) -> TextPathBaseline {
        self.baseline
    }
}

impl TextPathBaseline {
    /// 🔎️ [`TextPathPreparation`] run to completion.
    pub fn of(document: &DrawingSnapshot, id: &str) -> Option<Self> {
        let mut preparation = TextPathPreparation::new(document, id)?;
        preparation.advance(usize::MAX);
        Some(preparation.finish())
    }

    /// 📍️ The handle in drawing coordinates for the reference `path`.
    pub fn handle(&self, path: &DrawingTextPath) -> Option<[f64; 2]> {
        offset_point(&self.line, path).map(|point| moved(self.matrix, point))
    }

    /// 🔁️ The sampled path in drawing coordinates.
    pub fn outline(&self) -> Vec<PathSegment> {
        let mut length = None;
        self.line.iter().map(|[x, y, at, ..]| {
            let to = moved(self.matrix, [*x, *y]);
            if length.replace(*at).is_none_or(|before| before == *at) { PathSegment::Move { to } } else { PathSegment::Line { to } }
        }).collect()
    }

    /// ↔️ [`drag_offset`] of a press at `start` released at `cursor`, both in drawing coordinates.
    pub fn drag(&self, start: [f64; 2], cursor: [f64; 2]) -> Option<DrawingTextPath> {
        drag_offset(&self.line, &self.path, moved(self.inverse, start), moved(self.inverse, cursor))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
