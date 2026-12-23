//! ✂️ Authored non-destructive crop of an image layer: the visible part of its asset.

/// 📏️ Largest authored magnitude of a crop edge in asset pixels.
pub const MAX_IMAGE_CROP: f64 = 1e9;

/// ✂️ The visible rectangle of an image asset in asset pixels; an image without it shows the whole asset.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct DrawingImageCrop {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl DrawingImageCrop {
    pub fn valid(&self) -> bool {
        [self.x, self.y].iter().all(|value| (0.0..=MAX_IMAGE_CROP).contains(value)) && [self.width, self.height].iter().all(|value| *value > 0.0 && *value <= MAX_IMAGE_CROP)
    }
    pub const fn rectangle(&self) -> [f64; 4] {
        [self.x, self.y, self.width, self.height]
    }
    pub const fn from_rectangle([x, y, width, height]: [f64; 4]) -> Self {
        Self { x, y, width, height }
    }
    /// 🔍️ The same relative part of an asset of `to` pixels that this crop shows of one of `from` pixels; `None` when that is the whole asset.
    pub fn rescaled(&self, from: [f64; 2], to: [f64; 2]) -> Option<Self> {
        let axis = |start: f64, length: f64, from: f64, to: f64| {
            let start = (start * to / from).min((to - 1.0).max(0.0));
            (start, (length * to / from).max(1.0).min(to - start))
        };
        let ((x, width), (y, height)) = (axis(self.x, self.width, from[0], to[0]), axis(self.y, self.height, from[1], to[1]));
        ([x, y, width, height] != [0.0, 0.0, to[0], to[1]]).then_some(Self { x, y, width, height })
    }
}
