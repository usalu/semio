//! 🧷️ A reconstruction from cameras that are known beforehand: they are placed as given and the tracks triangulated from them,
//! in place of the search for them. See [`super`].

use super::*;

impl IncrementalSfm {
    /// 🎯️ Places the given cameras and forgets every point.
    pub fn adopt_cameras(&mut self, cameras: Vec<(usize, CameraPose)>) {
        self.cameras = cameras;
        self.points.clear();
    }

    /// ⏱️ Triangulates the next `budget` tracks from the placed cameras; `true` once `cursor` passed the last track.
    pub fn triangulate_known(&mut self, cursor: &mut usize, budget: usize) -> bool {
        let end = cursor.saturating_add(budget.max(1)).min(self.tracks.tracks.len());
        for track in *cursor..end {
            self.triangulate_track(track, None);
        }
        *cursor = end;
        end == self.tracks.tracks.len()
    }
}

impl Reconstruction {
    /// 🌐️ Moves the whole model by `similarity`: points are mapped, cameras keep seeing what they saw.
    pub fn transform(&mut self, similarity: &Sim3) {
        for point in &mut self.points {
            *point = similarity.act(*point);
        }
        for (_, pose) in &mut self.cameras {
            let turned = pose.0.r.semio_compose_rs(&similarity.r.inverse());
            let moved = turned.act(similarity.t);
            let translation = std::array::from_fn(|axis| pose.0.t[axis] * similarity.s - moved[axis]);
            *pose = CameraPose(Se3 { r: turned, t: translation });
        }
    }
}

impl IncrementalSfm {
    /// 🔗️ The verified picture pairs with their matches.
    pub fn matched_pairs(&self) -> &[(usize, usize, Vec<Match>)] {
        &self.pairwise_matches
    }
}
