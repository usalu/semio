//! 🏷️ Checks glTF asset compatibility independently of the GLB container version.
use crate::standards::v2_0::subsets::any::schema::snapshot::GltfAsset;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Part {
    #[default]
    Start,
    Major,
    Dot,
    Minor,
}

/// 🔢️ Checks one byte of the target or minimum version per step, including long legal digit sequences.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GltfAssetVersionCheck {
    target_major: Option<u8>,
    part: Part,
    major: u8,
    minor_nonzero: bool,
    offset: usize,
    finished: bool,
}

impl GltfAssetVersionCheck {
    pub fn finished(&self) -> bool { self.finished }

    /// 🧭️ Checks the target's syntax and honors the explicit minimum when one is present.
    pub fn advance(&mut self, asset: &GltfAsset) -> Result<bool, &'static str> {
        if self.finished { return Ok(true); }
        let minimum = self.target_major.is_some();
        let version = if minimum { asset.min_version.as_deref().ok_or("glTF minimum version changed")? } else { asset.version.as_str() };
        let invalid = if minimum { "glTF asset.minVersion must be major.minor" } else { "glTF asset.version must be major.minor" };
        if let Some(byte) = version.as_bytes().get(self.offset).copied() {
            self.part = match (self.part, byte) {
                (Part::Start | Part::Major, b'0'..=b'9') => {
                    self.major = (self.major * 10 + (byte - b'0')).min(3);
                    Part::Major
                }
                (Part::Major, b'.') => Part::Dot,
                (Part::Dot | Part::Minor, b'0'..=b'9') => {
                    self.minor_nonzero |= byte != b'0';
                    Part::Minor
                }
                _ => return Err(invalid),
            };
            self.offset += 1;
            return Ok(false);
        }
        if self.part != Part::Minor { return Err(invalid); }
        if let Some(target_major) = self.target_major {
            if self.major != 2 || self.minor_nonzero { return Err("the glTF asset requires an unsupported minimum version"); }
            if target_major < self.major { return Err("glTF asset.minVersion exceeds asset.version"); }
        } else if asset.min_version.is_some() {
            *self = Self { target_major: Some(self.major), ..Self::default() };
            return Ok(false);
        } else if self.major != 2 {
            return Err("the glTF asset uses an unsupported major version");
        }
        self.finished = true;
        Ok(true)
    }
}
