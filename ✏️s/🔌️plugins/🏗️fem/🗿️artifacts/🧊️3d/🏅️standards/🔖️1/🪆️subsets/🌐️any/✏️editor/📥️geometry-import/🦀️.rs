//! 📥️ Typed outline, extrusion and original vertex identities from the geometry media port.

use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemAxis, FemSolid};

#[path = "📋️validate.rs"]
mod validate;
use validate::{Advance, GeometryValidation};

pub(super) const PORT: &str = "geometry:in";
pub(super) const SCHEMA: &str = "geometry";

#[derive(semio_framework_value::FromValue, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned)]
#[value(crate = "::semio_framework_value", rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct GeometryImport {
    outline: Vec<[f64; 2]>,
    holes: Option<Vec<Vec<[f64; 2]>>>,
    footprint_vertex_ids: Vec<Vec<String>>,
    base_z: Option<f64>,
    height: Option<f64>,
    layers: Option<u32>,
    axis: Option<String>,
}

impl GeometryImport {
    fn holes(&self) -> &[Vec<[f64; 2]>] {
        self.holes.as_deref().unwrap_or_default()
    }

    fn ring(&self, rank: usize) -> Option<&[[f64; 2]]> {
        match rank.checked_sub(1) {
            None => Some(&self.outline),
            Some(rank) => self.holes().get(rank).map(Vec::as_slice),
        }
    }

    /// 📐️ Converts the accepted media into an authored solid with its original footprint IDs.
    pub(super) fn into_solid(self, id: String, name: String, material_id: String) -> Result<FemSolid, ValueError> {
        let mut validation = GeometryValidation::new(&self)?;
        let mut index = Vec::new();
        let extrusion = loop {
            match validation.advance(&self, &mut index)? {
                Advance::Progress => {}
                Advance::Reserve(total) => index.try_reserve_exact(total).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "geometry identity index allocation failed"))?,
                Advance::Done(extrusion) => break extrusion,
            }
        };
        let Self { outline, holes, footprint_vertex_ids, .. } = self;
        Ok(FemSolid { id, name, outline, holes: holes.unwrap_or_default(), footprint_vertex_ids, base_z: extrusion.base, height: extrusion.height, layers: extrusion.layers, mesh_size: Some(0.5), material_id, axis: extrusion.axis })
    }
}

#[cfg(test)]
#[test]
fn typed_geometry_import_follows_portable_vectors() {
    let rows = semio_framework_pack_json::parse(include_str!("🧪️tests/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for row in rows.as_array().unwrap() {
        let payload = row.get("payload").unwrap();
        let geometry = semio_framework_pack_json::from_json_str::<GeometryImport>(&payload.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject);
        let solid = geometry.and_then(|geometry| geometry.into_solid("sol".into(), "Geometry".into(), "steel".into()));
        let expected = row.get("expected").unwrap();
        match solid {
            Ok(solid) => {
                assert_eq!(&semio_framework_pack_json::json!([solid.base_z, solid.height, solid.layers, solid.axis.key()]), expected);
                assert_eq!(&semio_framework_pack_json::json!(solid.footprint_vertex_ids), payload.get("footprintVertexIds").unwrap());
            }
            Err(_) => assert!(expected.is_null(), "{}", row.get("id").unwrap()),
        }
    }
}
