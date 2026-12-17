    /// ♻️ Adopts the gradient map for original-grant retirement.
    pub fn begin_gradient_retirement(&mut self, output: &mut Option<semio_framework_value::retirement::controlled::ControlledRetirement<BTreeMap<String,SvgNode>>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        use semio_framework_value::retirement::controlled::ControlledRetirement;
        if !self.cancelled || output.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG gradient retirement slots invalid")); }
        if self.gradients.is_empty() { return Ok(Default::default()); }
        let copy=std::mem::size_of::<BTreeMap<String,SvgNode>>() * 2 + std::mem::size_of::<Option<ControlledRetirement<BTreeMap<String,SvgNode>>>>();
        let grant=effect.grant();
        if grant.maximum_items==0 || grant.maximum_copy_bytes<copy || grant.maximum_depth==0 || effect.remaining_work_units()?<copy as u64 {return Ok(Default::default());}
        if !effect.performed(copy as u64)? {return Ok(Default::default());}
        *output=Some(ControlledRetirement::retain(std::mem::take(&mut self.gradients)));
        Ok(RetainedCloneProgress {copied_items:1,copied_bytes:copy,..Default::default()})
    }
    /// ♻️ Adopts the partial drawing snapshot for original-grant retirement.
    pub fn begin_document_retirement(&mut self, output: &mut Option<semio_framework_value::retirement::controlled::ControlledRetirement<DrawingSnapshot>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        use semio_framework_value::retirement::controlled::ControlledRetirement;
        if !self.cancelled || output.is_some() {return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"SVG document retirement slots invalid"));}
        if self.document.is_none() {return Ok(Default::default());}
        let copy=std::mem::size_of::<Option<DrawingSnapshot>>() + std::mem::size_of::<DrawingSnapshot>() + std::mem::size_of::<Option<ControlledRetirement<DrawingSnapshot>>>();
        let grant=effect.grant();
        if grant.maximum_items==0 || grant.maximum_copy_bytes<copy || grant.maximum_depth==0 || effect.remaining_work_units()?<copy as u64 {return Ok(Default::default());}
        if !effect.performed(copy as u64)? {return Ok(Default::default());}
        *output=Some(ControlledRetirement::retain(self.document.take().expect("checked SVG document")));
        Ok(RetainedCloneProgress {copied_items:1,copied_bytes:copy,..Default::default()})
    }
