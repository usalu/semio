//! 🍽️ The cut faces one request draws: touching or overlapping bodies of one layer, ink and opacity are one face, as are the touching parts of one body.

use semio_renderer_projected_linework::union::{SectionUnion, Touching};

use super::candidates::Settings;
use super::model::{FrameCut, IconSvgModel};
use super::paint::encode;

/// 🍰️ One cut face: how it looks and which bodies of the section it unites.
pub(super) struct CutFace {
    pub target: u32,
    pub ink: [u8; 3],
    pub opacity: f32,
    pub ink_visible: bool,
    pub members: Vec<u32>,
}

/// 🪢️ Groups the bodies of a section and unites every group the section does not hold yet, in bounded steps.
pub(super) struct Uniting {
    bodies: Vec<CutFace>,
    touching: Option<Touching>,
    faces: Vec<CutFace>,
    at: usize,
    union: Option<SectionUnion>,
}

impl Uniting {
    pub(super) fn new(model: &IconSvgModel, cut: &FrameCut, settings: &Settings) -> Self {
        let mut looks = Vec::new();
        let mut bodies = Vec::new();
        for (index, body) in cut.bodies.iter().enumerate() {
            let primitive = &model.primitives[model.triangles[body.face].primitive as usize];
            let Some((route, section)) = settings.layers.route(primitive.layer).zip(settings.section.as_ref()) else { continue };
            let surface = settings.shading.material.unwrap_or(primitive.surface);
            let ink = section.ink.unwrap_or_else(|| encode(settings.shading.albedo(&surface, route.fill)).map(|channel| channel >> 1));
            let base_opacity = surface.opacity([1.0; 4]) * route.opacity * primitive.opacity;
            let opacity = base_opacity * section.opacity;
            let ink_visible = base_opacity > 0.0;
            let look = (route.target, ink, opacity.to_bits(), ink_visible);
            let key = looks.iter().position(|known| *known == look).unwrap_or_else(|| {
                looks.push(look);
                looks.len() - 1
            });
            bodies.push((key as u32, CutFace { target: route.target, ink, opacity, ink_visible, members: vec![index as u32] }));
        }
        let touching = Touching::new(&cut.plane, cut.tolerance, bodies.iter().map(|(key, face)| (&cut.bodies[face.members[0] as usize], *key)));
        Self { bodies: bodies.into_iter().map(|(_, face)| face).collect(), touching: Some(touching), faces: Vec::new(), at: 0, union: None }
    }

    /// 🪜️ One bounded part of the work; the faces once complete.
    pub(super) fn step(&mut self, cut: &mut FrameCut) -> Option<Vec<CutFace>> {
        if let Some(touching) = self.touching.as_mut() {
            if let Some(groups) = touching.step() {
                self.touching = None;
                self.faces = groups.into_iter().map(|group| CutFace { members: group.iter().map(|&body| self.bodies[body].members[0]).collect(), ..self.bodies[group[0]] }).collect();
            }
            return None;
        }
        let Some(face) = self.faces.get(self.at) else { return Some(std::mem::take(&mut self.faces)) };
        if face.members.len() == 1 && cut.bodies[face.members[0] as usize].loops.len() < 2 || cut.united.contains_key(&face.members) {
            self.at += 1;
            return None;
        }
        let union = self.union.get_or_insert_with(|| SectionUnion::new(cut.plane, cut.tolerance, face.members.iter().map(|&body| &cut.bodies[body as usize])));
        if let Some(areas) = union.step() {
            cut.united.insert(face.members.clone(), areas);
            self.union = None;
        }
        None
    }
}
