import pathlib
import sys
ticket = pathlib.Path(sys.argv[1])
file = ticket / "🗑️generated/paste-dense-scalar-donation/fixed-scalar.rs"
text = file.read_text()
def edit(old, new):
    global text
    assert text.count(old) == 1, old
    text = text.replace(old, new)
edit("DenseArrayValues, DenseCellReceipt", "DenseArrayValues, DenseCellReceipt, DenseDonorClose")
edit("recovery:Option<RetainedCloneProgress>}", "recovery:Option<RetainedCloneProgress>,dense:Option<DenseDonorClose>}")
edit("values: &'a DenseArrayValues, receipt:", "values: &'a mut DenseArrayValues, receipt:")
edit("owner: &mut Option<Self>, values: &DenseArrayValues,", "owner: &mut Option<Self>, values: &mut DenseArrayValues,")
edit("            Self::Dense { .. } => size_of::<Option<DenseCellReceipt>>(),", "            Self::Dense { .. } => size_of::<Option<DenseCellReceipt>>() + size_of::<Option<DenseDonorClose>>(),")
edit("    fn clear(&mut self)", """    fn dense_identity(&self) -> Result<Option<DenseDonorClose>, ValueError> {
        match self {
            Self::Page(_) => Ok(None),
            Self::Dense { values, receipt } => values.donor_close_identity(receipt.as_ref().ok_or_else(invalid)?).map(Some).ok_or_else(invalid),
        }
    }

    fn finish_dense(&mut self, close: DenseDonorClose) -> Result<(), ValueError> {
        match self { Self::Dense { values, .. } => values.finish_donor_close(close), _ => Err(invalid()) }
    }

    fn clear(&mut self)""")
marker = "        let demand = RetirementDemand {\n            copy_bytes: size_of::<Option<Self>>() + donation.copy_bytes()"
edit(marker, "        let dense = donation.dense_identity()?;\n" + marker)
edit("pending: Some(progress), recovery: None });", "pending: Some(progress), recovery: None, dense });")
marker = "        *header = None;\n        Ok(true)"
edit(marker, "        if let Some(close) = dense { donation.finish_dense(close)?; }\n" + marker)
marker = "    pub(super) fn recover_header(header:&mut Option<FixedScalarHeaderReceipt>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{"
edit(marker, marker + """
        Self::recover_empty_header(header, None, cx)
    }

    /// 🧾 Recovers an already-empty donor header and settles its exact dense destination latch.
    pub(super) fn recover_dense_header(
        header: &mut Option<FixedScalarHeaderReceipt>, values: &mut DenseArrayValues, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        Self::recover_empty_header(header, Some(values), cx)
    }

    fn recover_empty_header(
        header: &mut Option<FixedScalarHeaderReceipt>, mut dense: Option<&mut DenseArrayValues>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {""")
marker = "        let Some(value)=header.as_ref() else{return Ok(true);};"
edit(marker, marker + """
        let close = value.dense;
        if !matches!((close, dense.as_deref()), (None, None))
            && !close.is_some_and(|identity| dense.as_deref().is_some_and(|values| values.matches_donor_close(identity)))
        { return Err(invalid().into()); }
""")
edit("let demand=RetirementDemand{copy_bytes:3*size_of::<Option<FixedScalarHeaderReceipt>>(),depth:1,..Default::default()};",
     "let demand=RetirementDemand{copy_bytes:3*size_of::<Option<FixedScalarHeaderReceipt>>()+usize::from(close.is_some())*size_of::<Option<DenseDonorClose>>(),depth:1,..Default::default()};")
edit("        *header=None;Ok(true)", "        if let Some(identity) = close { dense.as_deref_mut().ok_or_else(invalid)?.finish_donor_close(identity)?; }\n        *header=None;Ok(true)")
file.write_text(text)
