/// 🫴️ Appends the original donor with one original-effect charge per traversed step.
pub fn push_reserved_effect(&mut self, input: &mut Option<T>, effect: &mut semio_framework_value_control_contract::RetainedAllocationEffect<'_>) -> semio_framework_value_control_contract::RetainedWorkOutcome {
    use semio_framework_value_control_contract::{retained_clone_grant_admits, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, ValueError, ValueRefusalKind};
    fn pay(effect: &mut semio_framework_value_control_contract::RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.performed(1)? { Ok(()) } else { Err(ValueError::literal(ValueRefusalKind::WorkLimit, "original append exceeded Work")) }
    }
    let boundary = effect.performed_boundary();
    let result = (|| {
        if input.is_none() { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let quoted = self.push_reserved_source_work_demand().map_err(ValueError::from)?;
        let demand = self.push_reserved_source_demand().map_err(ValueError::from)?;
        if effect.grant().maximum_items == 0 || !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < quoted { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let index = self.length;
        let page = index / self.page_items();
        let root_height = self.height();
        pay(effect)?;
        let mut remaining = page;
        let mut page_height = 0;
        while remaining != 0 { pay(effect)?; remaining >>= 4; page_height += 1; }
        if page_height > root_height { return Err(ValueError::invariant("original append path exceeds its reserved root")); }
        let mut link = &mut self.root;
        for height in (0..=root_height).rev() {
            pay(effect)?;
            match link.first_mut() {
                Some(Page::Branch { children, .. }) => {
                    if height == 0 { return Err(ValueError::invariant("original append branch exceeds its root height")); }
                    link = &mut children[Self::slot(page, height)];
                }
                Some(Page::Leaf { items, .. }) => {
                    if size_of::<T>() != 0 && items.len() == items.capacity() { return Err(ValueError::invariant("original append backing is full")); }
                    pay(effect)?;
                    items.push(input.take().expect("funded original donor"));
                    self.length = index + 1;
                    return Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
                }
                None => return Err(ValueError::invariant("original append reserved path is absent")),
            }
        }
        Err(ValueError::invariant("original append reserved leaf is absent"))
    })();
    let work = effect.performed_since(boundary).expect("original append retains its Work receipt");
    RetainedWorkOutcome { result, work }
}
