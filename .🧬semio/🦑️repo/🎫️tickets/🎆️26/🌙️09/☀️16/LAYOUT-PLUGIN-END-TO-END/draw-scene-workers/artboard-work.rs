//! 📐️ Bounded fallback artboard dimensions from the original drawing tree.
use super::*;
use semio_framework_value::paged::Utf8Text;
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, PathSegment};
use semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix;
use semio_s_artifact_draw_drawing_geometry::{segment_bounds, shape_path_segment};

const DEPTH: usize = 32;

pub(super) struct ArtboardWork {
    positions: [usize; DEPTH], depth: usize, done: bool, failed: bool,
    segment: usize, pen: [f64;2], origin: [f64;2], has_bounds: bool,
    max_x: f64, max_y: f64,
    chunk: usize, offset: usize, columns: usize, current: usize, lines: usize, carriage: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_draw_drawing_model::{create_drawing_group_layer, create_drawing_shape_layer_rect, create_drawing_text_layer, identity::DrawingIdentity, DrawingRect};

    fn identity(value:&str) -> DrawingIdentity { DrawingIdentity::admit(value.to_string().into()).unwrap() }

    #[test]
    fn funded_artboard_matches_complete_geometry_owner() {
        let mut document = DrawingSnapshot::default();
        document.artboard = None;
        let mut rect = create_drawing_shape_layer_rect(identity("rect"),"rect");
        if let DrawingLayerNode::Shape(shape) = &mut rect { shape.rect = Some(DrawingRect { x: 4.0, y: 7.0, width: 20.0, height: 30.0 }); }
        let mut text = create_drawing_text_layer(identity("text"),"text");
        if let DrawingLayerNode::Text(body) = &mut text { body.content = "ä\r\nabc\rx".into(); body.x = 2.0; body.y = 3.0; }
        let mut group = create_drawing_group_layer(identity("group"),"group");
        if let DrawingLayerNode::Group(body) = &mut group { body.children.push(rect); body.children.push(text); }
        document.layers.push(group);
        let expected = semio_s_artifact_draw_drawing_geometry::resolve_drawing_artboard(&document).unwrap();
        let mut work = ArtboardWork::new();
        assert_eq!(work.step(&document,RetainedCloneGrant::default()),RetainedCloneProgress::default());
        assert!(!work.done());
        let grant = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:std::mem::size_of::<ArtboardWork>(), maximum_depth:1, ..Default::default() };
        let mut turns = 0;
        while !work.done() { let progress = work.step(&document,grant); assert_eq!(progress.copied_items,1); turns += 1; assert!(turns < 1000); }
        assert_eq!(work.dimensions(),Some([expected.width,expected.height]));
    }

    #[test]
    fn empty_artboard_defaults_without_claiming_depth_failure() {
        let mut document = DrawingSnapshot::default(); document.artboard = None;
        let mut work = ArtboardWork::new();
        let grant = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:std::mem::size_of::<ArtboardWork>(), maximum_depth:1, ..Default::default() };
        work.step(&document,grant);
        assert_eq!(work.dimensions(),Some([1024.0,1024.0]));
    }

    #[test]
    fn excess_group_depth_is_refused_without_recursion() {
        let mut layer = create_drawing_shape_layer_rect(identity("leaf"),"leaf");
        for _ in 0..DEPTH {
            let mut group = create_drawing_group_layer(identity("group"),"group");
            if let DrawingLayerNode::Group(body) = &mut group { body.children.push(layer); }
            layer = group;
        }
        let mut document = DrawingSnapshot::default(); document.artboard = None; document.layers.push(layer);
        let mut work = ArtboardWork::new();
        let grant = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:std::mem::size_of::<ArtboardWork>(), maximum_depth:1, ..Default::default() };
        while !work.done() { work.step(&document,grant); }
        assert_eq!(work.dimensions(),None);
    }
}

impl ArtboardWork {
    pub(super) fn new() -> Self {
        Self { positions: [0; DEPTH], depth: 1, done: false, failed: false, segment: 0, pen: [0.0;2], origin: [0.0;2], has_bounds: false, max_x: 0.0, max_y: 0.0, chunk: 0, offset: 0, columns: 0, current: 0, lines: 1, carriage: false }
    }

    pub(super) fn done(&self) -> bool { self.done }

    pub(super) fn dimensions(&self) -> Option<[f64;2]> {
        if !self.done || self.failed { return None; }
        Some(if self.max_x <= 0.0 || self.max_y <= 0.0 { [1024.0,1024.0] } else { [self.max_x,self.max_y] })
    }

    fn current_layer<'a>(&self, document: &'a DrawingSnapshot) -> Option<&'a DrawingLayerNode> {
        let mut rows = &document.layers;
        for level in 0..self.depth {
            let layer = rows.get(self.positions[level])?;
            if level + 1 == self.depth { return Some(layer); }
            let DrawingLayerNode::Group(group) = layer else { return None };
            rows = &group.children;
        }
        None
    }

    fn next_layer(&mut self) {
        self.positions[self.depth-1] += 1;
        self.segment = 0; self.pen = [0.0;2]; self.origin = [0.0;2]; self.has_bounds = false;
        self.chunk = 0; self.offset = 0; self.columns = 0; self.current = 0; self.lines = 1; self.carriage = false;
    }

    fn rectangle(&mut self, x:f64, y:f64, width:f64, height:f64, matrix:[f64;6]) {
        for [px,py] in [[x,y],[x+width,y],[x+width,y+height],[x,y+height]] {
            self.max_x = self.max_x.max(matrix[0]*px+matrix[2]*py+matrix[4]);
            self.max_y = self.max_y.max(matrix[1]*px+matrix[3]*py+matrix[5]);
        }
    }

    fn path_segment(&mut self, segment: &PathSegment, matrix:[f64;6]) {
        if !matches!(segment, PathSegment::Close) || self.has_bounds {
            let bounds = segment_bounds(segment,self.pen,self.origin,matrix);
            self.max_x = self.max_x.max(bounds[0]+bounds[2]);
            self.max_y = self.max_y.max(bounds[1]+bounds[3]);
            self.has_bounds = true;
        }
        match segment {
            PathSegment::Move { to } => { self.pen = *to; self.origin = *to; }
            PathSegment::Line { to } | PathSegment::Quad { to, .. } | PathSegment::Cubic { to, .. } | PathSegment::Arc { to, .. } => self.pen = *to,
            PathSegment::Close => self.pen = self.origin,
        }
        self.segment += 1;
    }

    pub(super) fn step(&mut self, document:&DrawingSnapshot, grant:RetainedCloneGrant) -> RetainedCloneProgress {
        let bytes = std::mem::size_of::<Self>();
        if self.done || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return RetainedCloneProgress::default(); }
        match self.current_layer(document) {
            None if self.depth == 1 => self.done = true,
            None => { self.depth -= 1; self.next_layer(); }
            Some(DrawingLayerNode::Group(group)) => {
                if group.children.is_empty() { self.next_layer(); }
                else if self.depth == DEPTH { self.failed = true; self.done = true; }
                else { self.positions[self.depth] = 0; self.depth += 1; }
            }
            Some(DrawingLayerNode::Path(path)) => {
                if let Some(segment) = path.segments.get(self.segment) { self.path_segment(segment,drawing_transform_to_matrix(&path.base.transform)); } else { self.next_layer(); }
            }
            Some(DrawingLayerNode::Shape(shape)) => {
                if let Some(segment) = shape_path_segment(shape,self.segment) { self.path_segment(&segment,drawing_transform_to_matrix(&shape.base.transform)); } else { self.next_layer(); }
            }
            Some(DrawingLayerNode::Image(image)) => { self.rectangle(0.0,0.0,image.width,image.height,drawing_transform_to_matrix(&image.base.transform)); self.next_layer(); }
            Some(DrawingLayerNode::Text(text)) => {
                for _ in 0..64 {
                    if self.chunk >= text.content.text_chunk_count() { break; }
                    let chunk = text.content.text_chunk(self.chunk).unwrap_or("").as_bytes();
                    if let Some(&byte) = chunk.get(self.offset) {
                        self.offset += 1;
                        if byte == b'\n' && self.carriage { self.carriage = false; }
                        else {
                            if byte == b'\n' || byte == b'\r' { self.columns = self.columns.max(self.current); self.current = 0; self.lines += 1; }
                            else if byte & 0xc0 != 0x80 { self.current += 1; }
                            self.carriage = byte == b'\r';
                        }
                    } else { self.chunk += 1; self.offset = 0; }
                }
                if self.chunk >= text.content.text_chunk_count() {
                    let width = (self.columns.max(self.current) as f64 * text.size * 0.6).max(8.0);
                    let height = (self.lines as f64 * text.size * semio_framework_2d::text::DRAWING_TEXT_LINE_HEIGHT).max(8.0);
                    self.rectangle(text.x,text.y,width,height,drawing_transform_to_matrix(&text.base.transform));
                    self.next_layer();
                }
            }
            Some(DrawingLayerNode::Boolean(_) | DrawingLayerNode::Trace(_)) => self.next_layer(),
        }
        RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }
    }
}
