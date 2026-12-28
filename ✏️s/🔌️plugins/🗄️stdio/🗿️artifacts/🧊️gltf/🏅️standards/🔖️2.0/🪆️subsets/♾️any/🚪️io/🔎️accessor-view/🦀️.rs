//! 🔎️ Indexed access to float accessor components without expanding dense buffers.

use super::{decode_accessor, view_bytes, GltfComponentType, GltfDocument, GltfViewBytes};

/// 📏️ Reads individual float components from a validated dense range or decoded sparse values.
pub struct GltfFloatAccessorView<'a> {
    count: usize,
    width: usize,
    storage: Storage<'a>,
}

enum Storage<'a> {
    Dense { bytes: GltfViewBytes<'a>, start: usize, stride: usize },
    Decoded(Vec<f64>),
}

impl<'a> GltfFloatAccessorView<'a> {
    /// 📚️ Opens one float accessor against the document's resolved buffers.
    pub fn open(document: &GltfDocument, buffers: &'a [Vec<u8>], index: usize) -> Result<Self, String> {
        let record = document.accessors.get(index).ok_or("float accessor is absent")?;
        if record.component_type != GltfComponentType::Float || record.normalized {
            return Err("accessor is not a nonnormalized float".into());
        }
        let width = record.kind.components();
        let count = record.count.checked_mul(width).ok_or("float accessor count overflows")?;
        let storage = match record.buffer_view {
            Some(view) if record.sparse.is_none() && record.count > 0 => {
                let bytes = view_bytes(document, buffers, view)?;
                let element_bytes = width * size_of::<f32>();
                let stride = document.buffer_views[view].byte_stride.unwrap_or(element_bytes);
                let start = record.byte_offset;
                let end = (record.count - 1).checked_mul(stride).and_then(|offset| offset.checked_add(start)).and_then(|offset| offset.checked_add(element_bytes));
                if stride < element_bytes || end.is_none_or(|end| end > bytes.len()) {
                    return Err("float accessor reaches beyond its bufferView".into());
                }
                Storage::Dense { bytes, start, stride }
            }
            _ => Storage::Decoded(decode_accessor(document, buffers, index)?.components),
        };
        Ok(Self { count, width, storage })
    }

    /// 🎚️ Reads one flattened component using the accessor's element stride.
    pub fn component(&self, index: usize) -> Option<f64> {
        if index >= self.count {
            return None;
        }
        match &self.storage {
            Storage::Dense { bytes, start, stride } => {
                let byte = *start + index / self.width * *stride + index % self.width * size_of::<f32>();
                let component = f32::from_le_bytes(bytes.get(byte..byte + size_of::<f32>())?.try_into().ok()?);
                Some(f64::from(component))
            }
            Storage::Decoded(components) => components.get(index).copied(),
        }
    }
}
