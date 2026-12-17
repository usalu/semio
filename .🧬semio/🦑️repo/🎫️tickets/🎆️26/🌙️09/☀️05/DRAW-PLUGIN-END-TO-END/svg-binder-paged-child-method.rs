    /// 📄️ Reserves one original bound-child page under the caller effect.
    pub fn reserve_bound_child(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedWorkOutcome<semio_framework_value::PagedListReservationOutcome<semio_framework_value::RetainedCloneProgress>,semio_framework_value::PagedListReservationFailure>,semio_framework_value::ValueError>{
        let parent=self.stack.last_mut().ok_or_else(||semio_framework_value::ValueError::invariant("SVG child parent is absent"))?;
        Ok(parent.bound_children.reserve_one_funded(effect))
    }
    /// 📥️ Moves the original child into a previously funded parent page.
    pub fn append_bound_child(&mut self,child:&mut Option<SvgNode>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedWorkOutcome,semio_framework_value::ValueError>{
        let parent=self.stack.last_mut().ok_or_else(||semio_framework_value::ValueError::invariant("SVG child parent is absent"))?;
        Ok(parent.bound_children.push_reserved_effect(child,effect))
    }
