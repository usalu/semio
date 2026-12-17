    /// 🧷️ Whether an emitted child remains with its original binder.
    pub fn has_pending_child(&self)->bool { self.pending_child.is_some() }
    /// 📏️ Whether the original parent has an admitted child slot.
    pub fn pending_child_has_slot(&self)->bool { self.pending_child.is_some() && self.stack.last().is_some_and(|parent|parent.bound_children.has_reserved_slot()) }
    /// 📄️ Reserves one page for the original pending child under the caller effect.
    pub fn reserve_pending_child(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedWorkOutcome<semio_framework_value::PagedListReservationOutcome<semio_framework_value::RetainedCloneProgress>,semio_framework_value::PagedListReservationFailure>,semio_framework_value::ValueError>{
        if self.pending_child.is_none(){return Err(semio_framework_value::ValueError::invariant("SVG pending child is absent"));}
        let parent=self.stack.last_mut().ok_or_else(||semio_framework_value::ValueError::invariant("SVG child parent is absent"))?;
        Ok(parent.bound_children.reserve_one_funded(effect))
    }
    /// 📥️ Moves the original pending child into an already funded parent page.
    pub fn append_pending_child(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedWorkOutcome,semio_framework_value::ValueError>{
        let parent=self.stack.last_mut().ok_or_else(||semio_framework_value::ValueError::invariant("SVG child parent is absent"))?;
        Ok(parent.bound_children.push_reserved_effect(&mut self.pending_child,effect))
    }
    /// ⏱️ Stops before a pending child needs a paged placement.
    pub fn advance_until_child(&mut self,budget:usize)->Result<bool,String>{
        if budget==0{return Err("SVG binding requires a positive work budget".into());}
        for _ in 0..budget {if self.done||self.pending_child.is_some(){break;}self.step()?;}
        Ok(self.done)
    }
