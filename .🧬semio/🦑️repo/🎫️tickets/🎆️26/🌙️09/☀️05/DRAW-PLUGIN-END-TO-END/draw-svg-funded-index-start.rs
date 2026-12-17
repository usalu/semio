/// 🌱️ Holds the original root while the first paged index frame is admitted.
#[derive(semio_framework_value::RetireOwned)]
pub struct DrawFundedIndexStart { pending: Option<IndexWork>, index: DrawPagedIndex }
impl DrawFundedIndexStart {
    /// 📥️ Transfers a bound root into a vacant original-owned builder.
    pub fn begin(root:&mut Option<SvgNode>,output:&mut Option<Self>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneProgress,semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};
        if root.is_none()||output.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG paged index input slots invalid"));}
        let copy=std::mem::size_of::<Option<SvgNode>>()+std::mem::size_of::<Option<IndexWork>>()+std::mem::size_of::<Option<Self>>();let grant=effect.grant();
        if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0||effect.remaining_work_units()?<copy as u64{return Ok(Default::default());}
        if !effect.performed(copy as u64)?{return Ok(Default::default());}
        *output=Some(Self{pending:Some(IndexWork::Node(root.take().expect("checked SVG root"))),index:DrawPagedIndex::default()});
        Ok(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})
    }
    /// 📄️ Reserves one original index page under its original effect.
    pub fn reserve(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<semio_framework_value::PagedListReservationOutcome<semio_framework_value::RetainedCloneProgress>,semio_framework_value::PagedListReservationFailure>{self.index.0.reserve_one_funded(effect)}
    /// 📤️ Places the original root frame into an already reserved page.
    pub fn append(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome{self.index.0.push_reserved_effect(&mut self.pending,effect)}
    /// 📦️ Transfers the initialized paged index only when its pending root has been placed.
    pub fn finish(owner:&mut Option<Self>,output:&mut Option<DrawPagedIndex>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneProgress,semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};
        if output.is_some()||!owner.as_ref().is_some_and(|owner|owner.pending.is_none()){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG paged index is not ready"));}
        let copy=std::mem::size_of::<Option<Self>>()+std::mem::size_of::<Option<DrawPagedIndex>>();let grant=effect.grant();
        if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0||effect.remaining_work_units()?<copy as u64{return Ok(Default::default());}
        if !effect.performed(copy as u64)?{return Ok(Default::default());}
        *output=Some(owner.take().expect("checked SVG paged index").index);
        Ok(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})
    }
}
