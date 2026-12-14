// 🎚️ Splice into the existing hosted-component module.
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::IfcComponentOverrides;

impl StagedExport {
    /// 🎚️ Commits the first Bed's source-authenticated occurrence overrides.
    pub fn first_furniture_overrides_issued(
        &mut self, read: &IfcSnapshotRead, family: &IfcFamilyTypeDonor, body: &IfcComponentBody,
        product: &IfcFurnitureComponentProduct, output: &mut Option<IfcComponentOverrides>, cx: &mut StepContext<'_>,
    ) -> Result<Option<u64>, InferenceWorkFailure> {
        self.original_component_writer(read)?.first_furniture_overrides_step(read, family, body, product, output, cx)
    }
}
