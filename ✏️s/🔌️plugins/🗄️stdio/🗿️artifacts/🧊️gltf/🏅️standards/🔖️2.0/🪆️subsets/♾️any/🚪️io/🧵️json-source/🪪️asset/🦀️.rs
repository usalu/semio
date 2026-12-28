//! 🪪️ Complete borrowed JSON projection of the glTF asset record.

use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfAsset, GltfJson};
use semio_framework_pack_json::{JsonWriteEdge, JsonWriteNode, JsonWriteSource};
use semio_framework_value::ValueError;
use super::{absent, key_at, node_at};

pub(super) struct AssetSource<'a>(pub(super) &'a GltfAsset);

impl AssetSource<'_> {
    fn present(&self, index: usize) -> bool {
        match index {
            0 => true,
            1 => self.0.generator.is_some(),
            2 => self.0.copyright.is_some(),
            3 => self.0.min_version.is_some(),
            4 => self.0.extensions.is_some(),
            5 => self.0.extras.is_some(),
            _ => false,
        }
    }

    fn json(&self, index: usize) -> Result<&GltfJson, ValueError> {
        match index {
            4 => self.0.extensions.as_ref(),
            5 => self.0.extras.as_ref(),
            _ => None,
        }.ok_or_else(absent)
    }
}

impl JsonWriteSource for AssetSource<'_> {
    fn traversal_edge_at_path(&self, path: &[usize], index: usize, cursor: usize) -> Result<JsonWriteEdge, ValueError> {
        if !path.is_empty() {
            return Ok(JsonWriteEdge { child: index, cursor: 0 });
        }
        let child = (cursor..6).find(|&field| self.present(field)).ok_or_else(absent)?;
        Ok(JsonWriteEdge { child, cursor: child + 1 })
    }

    fn node_at_path(&self, path: &[usize]) -> Result<JsonWriteNode<'_>, ValueError> {
        let Some((&field, tail)) = path.split_first() else {
            return Ok(JsonWriteNode::Object((0..6).filter(|&field| self.present(field)).count()));
        };
        match field {
            0..=3 if tail.is_empty() => {
                let text = match field {
                    0 => Some(self.0.version.as_str()),
                    1 => self.0.generator.as_deref(),
                    2 => self.0.copyright.as_deref(),
                    3 => self.0.min_version.as_deref(),
                    _ => None,
                }.ok_or_else(absent)?;
                Ok(JsonWriteNode::String(text))
            }
            4 | 5 => node_at(self.json(field)?, tail),
            _ => Err(absent()),
        }
    }

    fn object_key_at_path(&self, path: &[usize], index: usize) -> Result<&str, ValueError> {
        if path.is_empty() {
            if !self.present(index) { return Err(absent()); }
            return ["version", "generator", "copyright", "minVersion", "extensions", "extras"]
                .get(index).copied().ok_or_else(absent);
        }
        let (&field, tail) = path.split_first().ok_or_else(absent)?;
        key_at(self.json(field)?, tail, index)
    }
}
