//! 🖼️ Incremental framing of a completed painted drawing.
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene;
use semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneContent;

pub struct FramingWork { index: usize, bounds: Option<[f64;4]>, done: bool }

impl FramingWork {
    pub fn new(document: &DrawingSnapshot) -> Self {
        let bounds = document.artboard.as_ref().filter(|board| board.width > 0.0 && board.height > 0.0).map(|board| [0.0,0.0,board.width,board.height]);
        Self { index: 0, bounds, done: false }
    }

    pub fn done(&self) -> bool { self.done }

    pub fn result(&self) -> Option<[f64;4]> {
        self.done.then_some(self.bounds.unwrap_or([0.0,0.0,1024.0,1024.0]))
    }

    pub fn step(&mut self, scene: &PreparedScene, grant: RetainedCloneGrant) -> RetainedCloneProgress {
        let bytes = std::mem::size_of::<Self>();
        if self.done || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return RetainedCloneProgress::default(); }
        if let Some(node) = scene.plan.nodes.get(self.index) {
            if node.visible && node.opacity > 0.0 && node.groups.iter().all(|group| group.opacity > 0.0) {
                if let Some(mut next) = scene.geometry.get(self.index).and_then(|geometry| geometry.geometry_bounds) {
                    let stroke = match &node.content {
                        DocumentSceneContent::Path { stroke, .. } | DocumentSceneContent::Glyphs { stroke, .. } => stroke.as_ref(),
                        _ => None,
                    };
                    let radius = stroke.map_or(0.0, |stroke| stroke.width * 0.5);
                    let dx = radius * node.transform[0].hypot(node.transform[2]);
                    let dy = radius * node.transform[1].hypot(node.transform[3]);
                    next = [next[0]-dx,next[1]-dy,next[2]+dx,next[3]+dy];
                    self.bounds = Some(self.bounds.map_or(next, |old| [old[0].min(next[0]),old[1].min(next[1]),old[2].max(next[2]),old[3].max(next[3])]));
                }
            }
            self.index += 1;
        } else { self.done = true; }
        RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_draw_drawing_model::{PathSegment, fill_rule::FillRule};
    use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneNode, DocumentScenePlan};
    use semio_s_artifact_draw_drawing_scene_paint::scene::{PreparedGeometry, PreparedPaint, PreparedSceneCounts};

    #[test]
    fn funded_framing_matches_scene_view_bounds() {
        let segments = vec![PathSegment::Move { to:[-5.0,2.0] }, PathSegment::Line { to:[15.0,22.0] }];
        let transform = [1.0,0.0,0.0,1.0,3.0,4.0];
        let node = DocumentSceneNode { source_path:vec![0],locked_ancestors:0,id:"path".into(),groups:Vec::new(),transform,opacity:1.0,blend_mode:"normal".into(),visible:true,content:DocumentSceneContent::Path { segments:segments.clone(),fill_rule:FillRule::Evenodd,fill:None,stroke:None } };
        let view = semio_s_artifact_draw_drawing_scene::view::PreparedSceneNode { id:"path",groups:&[],transform,segments:std::borrow::Cow::Borrowed(&segments),fill:None,stroke:None,opacity:1.0,blend_mode:"normal",visible:true,fill_rule:Some("evenodd"),image:None,crop:None };
        let mut document = DrawingSnapshot::default(); document.artboard = None;
        let expected = semio_s_artifact_draw_drawing_scene::view::bounds(None,&[view]);
        let scene = PreparedScene { plan:DocumentScenePlan { assets:Vec::new(),nodes:vec![node] }, geometry:vec![PreparedGeometry { geometry_bounds:Some([-2.0,6.0,18.0,26.0]),bounds:None,paint:PreparedPaint::Empty }],flatness:0.1,counts:PreparedSceneCounts::default() };
        let mut work = FramingWork::new(&document);
        assert_eq!(work.step(&scene,RetainedCloneGrant::default()),RetainedCloneProgress::default());
        let grant = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:std::mem::size_of::<FramingWork>(), maximum_depth:1, ..Default::default() };
        while !work.done() { work.step(&scene,grant); }
        assert_eq!(work.result(),Some(expected));
    }
}
