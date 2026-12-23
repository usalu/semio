use super::*;

#[semio_framework_async_macros::async_test]
async fn every_example_builds_a_painted_document_that_opens_again() {
    for (id, _, _, _, description) in SCENES {
        let expected: serde_json::Value = serde_json::from_str(description).unwrap();
        let built = document(description).unwrap_or_else(|error| panic!("{id}: {error}"));
        assert_eq!(built.objects.len(), expected["objects"].as_array().unwrap().len(), "{id}");
        assert!(built.objects.iter().all(|object| !object.paint_layers[0].pixels.is_empty()), "{id}: every object is painted");
        let reopened = semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::parse_dsl(&print_dsl(&built)).unwrap_or_else(|error| panic!("{id}: {error:?}"));
        assert_eq!(reopened, built, "{id}");
    }
}

#[semio_framework_async_macros::async_test]
async fn every_example_surface_is_closed_and_faces_outward() {
    for (id, _, _, _, description) in SCENES {
        for object in &document(description).unwrap().objects {
            let part = semio_s_artifact_lowpoly_lowpoly_io::scene::scene_object(object).unwrap().unwrap();
            let volume: f32 = part.faces.iter().flat_map(|face| semio_s_artifact_lowpoly_lowpoly_io::scene::triangles_of(&part.positions, face).into_iter().map(|t| t.map(|i| part.positions[face.corners[i].vertex as usize]))).map(|[a, b, c]| (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0).sum();
            assert!(volume > 0.0, "{id}/{}: winding", object.name);
        }
    }
}
