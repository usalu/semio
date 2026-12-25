//! 🧾️ The layout as callers see it.

use crate::compiled::Model;
use crate::world::{Placed, World};
use semio_s_plugin_nest_foundation::{Hold, InstanceId, StockId};

/// 🧭️ Mirror (x to -x) first, then rotate by `angle` radians about the part origin, then move to `(x, y)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlanarPose {
    pub x: f64,
    pub y: f64,
    pub angle: f64,
    pub mirrored: bool,
}

/// 📌️ One placed instance.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlanarPlacement {
    pub instance: InstanceId,
    pub stock: StockId,
    pub pose: PlanarPose,
    pub hold: Hold,
}

impl World {
    /// 🧾️ The placement of an item, if it has one.
    pub(crate) fn placement(&self, item: usize) -> Option<PlanarPlacement> {
        let item = &self.items[item];
        item.place.as_ref().map(|p| PlanarPlacement { instance: item.instance, stock: self.sheets[p.sheet].id, pose: PlanarPose { x: p.at[0], y: p.at[1], angle: p.shape.angle, mirrored: p.shape.mirrored }, hold: item.hold })
    }

    /// 📌️ Puts an item at a pose given by the caller.
    pub(crate) fn put_pose(&mut self, model: &Model, item: usize, stock: StockId, pose: PlanarPose) {
        let part = &model.parts[self.items[item].instance.part as usize];
        let shape = part.orientations[stock.stock as usize].iter().find(|o| o.angle == pose.angle && o.mirrored == pose.mirrored).cloned().unwrap_or_else(|| part.orient(pose.angle, pose.mirrored));
        let sheet = self.open(model, stock);
        self.put(item, Placed { sheet, at: [pose.x, pose.y], shape });
    }
}
