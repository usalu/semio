//! 👥️ Typed member registry for every semio subset.

semio_os_kernel::space_member_groups! {
    pub enum SemioMembers, SemioMembersOpen {
        Animation(semio_s_artifact_stdio_semio_animation_member::SemioAnimationMember),
        Audio(semio_s_artifact_stdio_semio_audio_member::SemioAudioMember),
        Brep(semio_s_artifact_stdio_semio_brep_member::SemioBrepMember),
        Cad(semio_s_artifact_stdio_semio_cad_member::SemioCadMember),
        Document(semio_s_artifact_stdio_semio_document_member::SemioDocumentMember),
        Drawing(semio_s_artifact_stdio_semio_drawing_member::SemioDrawingMember),
        Flow(semio_s_artifact_stdio_semio_flow_member::SemioFlowMember),
        Graph(semio_s_artifact_stdio_semio_graph_member::SemioGraphMember),
        Image(semio_s_artifact_stdio_semio_image_member::SemioImageMember),
        Kit(semio_s_artifact_stdio_semio_kit_member::SemioKitMember),
        Mesh(semio_s_artifact_stdio_semio_mesh_member::SemioMeshMember),
        Model(semio_s_artifact_stdio_semio_model_member::SemioModelMember),
        Object(semio_s_artifact_stdio_semio_object_member::SemioObjectMember),
        Presentation(semio_s_artifact_stdio_semio_presentation_member::SemioPresentationMember),
        Table(semio_s_artifact_stdio_semio_table_member::SemioTableMember),
        Text(semio_s_artifact_stdio_semio_text_member::SemioTextMember),
        Value(semio_s_artifact_stdio_semio_value_member::SemioValueMember),
        Video(semio_s_artifact_stdio_semio_video_member::SemioVideoMember),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_os_kernel::os_store::MemberFactory;
    #[test]
    fn every_semio_subset_retains_its_typed_member_declaration() {
        let fixture:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/members.json")).unwrap();
        let mut actual:Vec<_>=SemioMembers::OPEN_DECLARATIONS.iter().map(|row|{assert_eq!(row.kind,fixture["kind"].as_str().unwrap());assert_eq!(row.standard,fixture["standard"].as_str().unwrap());assert_eq!(row.schema,fixture["schema"].as_str().unwrap());row.subset}).collect();
        let mut expected:Vec<_>=fixture["subsets"].as_array().unwrap().iter().map(|value|value.as_str().unwrap()).collect();
        actual.sort_unstable();expected.sort_unstable();assert_eq!(actual,expected);
    }
}
