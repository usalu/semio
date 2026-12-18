use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::{
    snapshot::Fem3dSnapshotValue,
    structure::{FemAxis, FemSolid},
};

fn main() {
    let solid = FemSolid {
        id: "s".into(),
        name: "Solid with opening".into(),
        outline: vec![[0., 0.], [4., 0.], [4., 4.], [0., 4.]],
        holes: vec![vec![[1., 1.], [2., 1.], [1., 2.]]],
        footprint_vertex_ids: vec![
            ["v-0000000000000001", "v-0000000000000002", "v-0000000000000003", "v-0000000000000004"].map(str::to_owned).to_vec(),
            ["v-0000000000000005", "v-0000000000000006", "v-0000000000000007"].map(str::to_owned).to_vec(),
        ],
        base_z: 0.,
        height: 1.,
        layers: 1,
        mesh_size: None,
        material_id: "m".into(),
        axis: FemAxis::Z,
    };
    let sibling = FemSolid { id: "sibling".into(), mesh_size: Some(0.125), ..solid.clone() };
    let source = Fem3dSnapshotValue { solids: vec![solid, sibling], ..Default::default() };
    let record = source.__dsl_to_record();
    for (field, value) in &record.fields {
        println!("{field}: {value:?}");
    }
}
