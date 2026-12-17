/// 🚶️ Owns ordered node slots in separately admitted pages while a cursor advances.
#[derive(semio_framework_value::RetireOwned,Default)]
pub struct DrawPagedNodeQueue { items: semio_framework_value::PagedList<Option<SvgNode>,{usize::MAX}>, front: usize }
impl DrawPagedNodeQueue {
    /// 📄️ Reserves one original queue page under the caller effect.
    pub fn reserve(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<semio_framework_value::PagedListReservationOutcome<semio_framework_value::RetainedCloneProgress>,semio_framework_value::PagedListReservationFailure>{self.items.reserve_one_funded(effect)}
    /// 📥️ Places one caller-owned node slot into an already admitted page.
    pub fn append(&mut self,input:&mut Option<Option<SvgNode>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome{if input.as_ref().is_some_and(Option::is_none){return semio_framework_value::RetainedWorkOutcome{result:Err(semio_framework_value::ValueError::invariant("SVG paged queue cannot admit an empty node")),work:0};}self.items.push_reserved_effect(input,effect)}
    /// 📤️ Moves one original node to a vacant output without shifting other pages.
    pub fn next(&mut self,output:&mut Option<SvgNode>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneProgress,semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};
        if output.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG paged queue output occupied"));}
        if self.front==self.items.len(){return Ok(Default::default());}
        let copy=std::mem::size_of::<Option<SvgNode>>() * 2 + std::mem::size_of::<usize>();
        let depth=self.items.next_get_depth_demand(self.front).map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG paged queue depth unavailable"))?;
        let work=self.items.get_source_work_demand(self.front).map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG paged queue work unavailable"))?.saturating_add(1);
        let grant=effect.grant();if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth<depth||effect.remaining_work_units()?<work{return Ok(Default::default());}
        if !effect.performed(work)?{return Ok(Default::default());}
        let slot=self.items.get_mut(self.front).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG paged queue slot missing"))?;
        *output=Some(slot.take().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG paged queue slot already moved"))?);self.front+=1;
        Ok(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})
    }
}
