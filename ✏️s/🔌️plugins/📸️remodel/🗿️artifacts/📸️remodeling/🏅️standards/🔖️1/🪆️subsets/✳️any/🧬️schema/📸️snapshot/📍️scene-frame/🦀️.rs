//! 📍️ Where the reconstruction sits in the world and which part of it is worked on. See [`super`].

use semio_framework_value_derive::{FromValue, ToValue};
use serde::{Deserialize, Serialize};

//#region 🔖️Domain
/// 📍️ Maps a reconstruction point `p` to `scale * R * p + translation` in metres, `R` the unit quaternion `rotation_wxyz`.
/// The default leaves every point where the reconstruction put it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[serde(rename_all = "camelCase", default)]
pub struct Placement {
    pub scale: f64,
    pub rotation_wxyz: [f64; 4],
    #[dsl(coord)]
    pub translation: [f64; 3],
}

impl Default for Placement {
    fn default() -> Self {
        Self { scale: 1.0, rotation_wxyz: [1.0, 0.0, 0.0, 0.0], translation: [0.0; 3] }
    }
}

impl Placement {
    /// 🕳️ Whether the placement moves no point.
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }

    /// 🌍️ The world position in metres of the reconstruction point `point`.
    pub fn world(&self, point: [f64; 3]) -> [f64; 3] {
        let turned = rotate(self.rotation_wxyz, point);
        std::array::from_fn(|axis| self.scale * turned[axis] + self.translation[axis])
    }
}

/// 📦️ An oriented box in reconstruction coordinates, that is before [`Placement`]: changing the placement leaves the stored
/// values unchanged, so the box moves with the model. Its corners in the world are
/// `scale * R_p * (center + R_r * (±hx, ±hy, ±hz)) + translation`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[serde(rename_all = "camelCase", default)]
pub struct RegionBox {
    #[dsl(coord)]
    pub center: [f64; 3],
    pub rotation_wxyz: [f64; 4],
    pub half_extents: [f64; 3],
}

impl RegionBox {
    /// 🧊️ The eight corners in the world. Bit 0, 1 and 2 of the index select the positive side along the box axes x, y and z.
    pub fn world_corners(&self, placement: &Placement) -> [[f64; 3]; 8] {
        std::array::from_fn(|corner| {
            let offset = std::array::from_fn(|axis| if corner & (1 << axis) == 0 { -self.half_extents[axis] } else { self.half_extents[axis] });
            let turned = rotate(self.rotation_wxyz, offset);
            placement.world(std::array::from_fn(|axis| self.center[axis] + turned[axis]))
        })
    }
}

/// 🔁️ Rotates `v` by the unit quaternion `q = (w, x, y, z)`.
fn rotate(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let [w, x, y, z] = q;
    let t = [2.0 * (y * v[2] - z * v[1]), 2.0 * (z * v[0] - x * v[2]), 2.0 * (x * v[1] - y * v[0])];
    [v[0] + w * t[0] + y * t[2] - z * t[1], v[1] + w * t[1] + z * t[0] - x * t[2], v[2] + w * t[2] + x * t[1] - y * t[0]]
}
//#endregion 🔖️Domain
