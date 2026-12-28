//! 🧫️ Builds authored structural vectors as actual Raster Pack wire.
use super::super::{RasterNativeAsset, RasterNativeDocument, RasterNativeImage, RasterNativeItem, RasterNativeLayer, RasterNativeMember, RasterNativeParameter, RasterNativeValue};
use crate::{layer_model::RasterTransform, RasterAssetChild, SemioImageSnapshot};
use serde_json::Value;

fn rows<'a>(base: &'a Value, name: &str) -> &'a [Value] {
    base[name].as_array().expect("structural rows")
}

fn number(row: &Value, name: &str) -> u64 {
    row[name].as_u64().expect("structural number")
}

fn text(row: &Value, name: &str) -> String {
    row[name].as_str().expect("structural text").into()
}

/// 🌲️ Projects one authored vector onto the literal native rows.
pub(crate) fn document(base: &Value, image: &SemioImageSnapshot) -> RasterNativeDocument {
    let layers = rows(base, "layers").iter().enumerate().map(|(index, row)| {
        let kind = text(row, "kind");
        RasterNativeLayer {
            parent: row["parent"].as_u64(), ordinal: number(row, "ordinal"), id: format!("layer-{index}"), name: format!("Layer {index}"),
            visible: true, locked: false, clipping: false, alpha_locked: false, opacity: 1.0, blend: "normal".into(), transform: RasterTransform::default(), mask: None,
            width: None, height: None, content: None, style: None, image: row["image"].as_str().map(Into::into),
            adjustment: (kind == "adjustment").then(|| "curves".into()), kind,
            parameters: rows(row, "parameters").iter().map(|row| RasterNativeParameter { key: text(row, "key"), root: number(row, "root") }).collect(),
        }
    }).collect();
    let assets = rows(base, "assets").iter().map(|row| {
        let key = text(row, "key");
        let minted = crate::mint_raster_image_child(&key, image);
        RasterNativeAsset {
            key, child: RasterAssetChild::new(minted.child_id.clone(), minted.target.clone()),
            image: Some(RasterNativeImage::from_snapshot(image, &mut semio_framework_value::NativeEncodeControl::new(usize::MAX, &mut |_| true)).expect("structural image row")),
        }
    }).collect();
    let values = rows(base, "values").iter().map(|row| {
        let kind = text(row, "kind");
        RasterNativeValue { boolean: None, signed: None, unsigned: None, float: None, text: (kind == "text").then(|| "point".into()), bytes: None, kind }
    }).collect();
    let items = rows(base, "items").iter().map(|row| RasterNativeItem { array: number(row, "array"), ordinal: number(row, "ordinal"), value: number(row, "value") }).collect();
    let members = rows(base, "members").iter().map(|row| RasterNativeMember { object: number(row, "object"), ordinal: number(row, "ordinal"), key: text(row, "key"), value: number(row, "value") }).collect();
    RasterNativeDocument { schema: crate::RASTER_DOCUMENT_SCHEMA.into(), id: "structural".into(), title: None, canvas: Default::default(), guides: Vec::new(), layers, assets, values, items, members }
}

/// 📦️ Encodes one authored vector under the canonical Raster Pack envelope.
pub(crate) fn pack(base: &Value, image: &SemioImageSnapshot) -> Vec<u8> {
    let inner = store::pack_rt::encode_document(&RasterNativeDocument::__dsl_spec(), &document(base, image).__dsl_to_record(), &store::PackEncodeOptions::default()).expect("structural record");
    let envelope = store::semio_format::SemioEnvelope::from_envelope_id(
        <crate::snapshot::RasterSnapshot as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1,
    ).expect("structural envelope");
    store::semio_format::wrap_binary(&envelope, &inner)
}
