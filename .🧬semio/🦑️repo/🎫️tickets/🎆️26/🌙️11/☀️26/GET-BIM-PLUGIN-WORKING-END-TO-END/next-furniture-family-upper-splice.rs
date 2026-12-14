// 🪑️ Splice into the existing hosted-component upper module.
impl StagedExport {
    /// 🧬️ Commits a distinct furniture family's source-authenticated labels.
    pub fn next_furniture_family_authoring_issued(
        &mut self, read:&IfcSnapshotRead, revision:[u8;32], prior_family:&IfcFurnitureFamilyUse,
        prior_body:&IfcComponentBody, prior:&IfcFurnitureComponentProduct,
        source:&mut Option<OriginalFamilyAuthoringSource>, output:&mut Option<IfcFirstFamilyAuthoring>, cx:&mut StepContext<'_>,
    ) -> Result<Option<[u64;3]>,InferenceWorkFailure> {
        if cx.is_cancelled() {return Err(semio_os_kernel::InferenceError::Cancelled.into());}
        let ordinal=prior.component_ordinal().checked_add(1).ok_or_else(|| ValueError::invariant("component ordinal overflow"))?;
        let writer=self.original_component_writer(read)?;
        let Some(source)=source.as_mut() else {
            if !cx.charge_retained_item(std::mem::size_of::<Option<OriginalFamilyAuthoringSource>>(),0,0)? {return Ok(None);}
            *source=Some(OriginalFamilyAuthoringSource::new());return Ok(None);
        };
        writer.next_furniture_family_authoring_step(read,prior_family,prior_body,prior,output,cx,
            |slot,cx| source.text_step(read,revision,ordinal,slot,cx))
    }
}
