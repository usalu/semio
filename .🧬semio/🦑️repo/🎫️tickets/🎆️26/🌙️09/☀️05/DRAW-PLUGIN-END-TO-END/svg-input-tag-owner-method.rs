    /// 📥️ Moves an already funded original source into a vacant input slot.
    pub fn begin_from_source(source: &mut Option<String>, input: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if source.is_none() || input.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG input source or destination invalid")); }
        let copy = std::mem::size_of::<Option<String>>() + std::mem::size_of::<Self>() + std::mem::size_of::<Option<Self>>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *input = Some(Self::new(source.take().expect("checked SVG source remains owned")));
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })
    }

    /// 🌱️ Establishes the original inline tag owner under its copy and work grant.
    pub fn begin_tag_accumulator(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if self.cancelled || self.taken || self.pending.is_some() || self.failure.is_some() || self.tag_capture.is_some() || self.tag_accumulator.is_some() {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG input cannot start a tag accumulator"));
        }
        let copy = std::mem::size_of::<Option<XmlTagAccumulator>>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        self.tag_accumulator = Some(XmlTagAccumulator::new());
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })
    }


    fn funded_tag_live(&self) -> Result<(), semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if self.cancelled || self.taken || self.pending.is_some() || self.failure.is_some() || self.tag_accumulator.is_none() {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG funded tag owner is not active"));
        }
        Ok(())
    }

    /// 🚦️ Captures one original start-tag turn under the source grant.
    fn advance_funded_tag_capture(&mut self, acknowledge: bool, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(XmlTagCaptureTurn, semio_framework_value::RetainedCloneProgress), XmlTagCaptureError> {
        self.funded_tag_live().map_err(XmlTagCaptureError::Funding)?;
        self.cursor.advance_with_funded_tag_capture(&mut self.tag_capture, self.tag_accumulator.as_ref().expect("checked tag owner"), acknowledge, effect)
    }

    /// 📥️ Queues the current captured range in the input-owned accumulator.
    pub fn queue_funded_tag_item(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(bool, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> {
        self.funded_tag_live()?;
        self.cursor.queue_captured_tag_item(&self.tag_capture, self.tag_accumulator.as_mut().expect("checked tag owner"), effect)
    }

    /// 🧵️ Retains at most one scalar or completed attribute from the original source.
    pub fn advance_funded_tag_item(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(XmlTagBuildTurn, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> {
        self.funded_tag_live()?;
        self.cursor.advance_tag_accumulator(&self.tag_capture, self.tag_accumulator.as_mut().expect("checked tag owner"), effect)
    }

    /// 🎟️ Funds one original tag string backing.
    pub fn reserve_funded_tag_buffer(&mut self, which: XmlTagBuffer, capacity: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        self.funded_tag_live()?;
        self.tag_accumulator.as_mut().expect("checked tag owner").reserve_buffer(which, capacity, effect)
    }

    /// 🎟️ Funds one original attribute-vector backing.
    pub fn reserve_funded_tag_attributes(&mut self, slots: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        self.funded_tag_live()?;
        self.tag_accumulator.as_mut().expect("checked tag owner").reserve_attributes(slots, effect)
    }

    /// 📦️ Publishes one fully retained start tag into an already funded cursor slot.
    pub fn commit_funded_tag(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(XmlTagCommitTurn, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> {
        self.funded_tag_live()?;
        self.cursor.commit_captured_tag(&mut self.tag_capture, &mut self.tag_accumulator, effect)
    }


    /// 🌳️ Moves a completed original XML document into a new binder under its inline transfer grant.
    pub fn begin_funded_binding(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if self.cancelled || self.taken || self.failure.is_some() || self.pending.is_none() || self.binding.is_some() || self.tag_capture.is_some() || self.tag_accumulator.is_some() {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG input cannot start funded binding"));
        }
        let copy = std::mem::size_of::<Option<XmlDocument>>() + std::mem::size_of::<SvgTreeBinding>() + std::mem::size_of::<Option<SvgTreeBinding>>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        self.binding = Some(SvgTreeBinding::new(self.pending.take().expect("checked XML document remains owned")));
        self.taken = true;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })
    }


    fn funded_xml_live(&self) -> Result<(), semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if self.cancelled || self.taken || self.pending.is_some() || self.failure.is_some() {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG funded XML owner is not active"));
        }
        Ok(())
    }

    /// 📐️ Quotes the original cursor's initial open-stack backing.
    pub fn initial_xml_stack_demand(&self, slots: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        self.funded_xml_live()?;
        self.cursor.initial_open_stack_demand(slots)
    }

    /// 🎟️ Funds the original cursor's initial open-stack backing.
    pub fn reserve_initial_xml_stack(&mut self, slots: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        self.funded_xml_live()?;
        self.cursor.reserve_initial_open_stack(slots, effect)
    }

    /// 📐️ Quotes a full original open-stack replacement.
    pub fn xml_stack_growth_demand(&self, slots: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        self.funded_xml_live()?;
        self.cursor.open_stack_growth_demand(slots)
    }

    /// 🎟️ Funds a full original open-stack replacement.
    pub fn grow_xml_stack(&mut self, slots: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        self.funded_xml_live()?;
        self.cursor.grow_open_stack(slots, effect)
    }

    /// 📐️ Quotes the original pending child-vector replacement.
    pub fn xml_child_growth_demand(&self, slots: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        self.funded_xml_live()?;
        self.cursor.child_growth_demand(slots)
    }

    /// 🎟️ Funds the original pending child-vector replacement.
    pub fn grow_xml_children(&mut self, slots: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        self.funded_xml_live()?;
        self.cursor.grow_pending_children(slots, effect)
    }

    /// 📐️ Quotes the original character-data buffer.
    pub fn initial_xml_text_demand(&self, bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        self.funded_xml_live()?;
        self.cursor.initial_text_buffer_demand(bytes)
    }

    /// 🎟️ Funds the original character-data buffer.
    pub fn reserve_initial_xml_text(&mut self, bytes: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        self.funded_xml_live()?;
        self.cursor.reserve_initial_text_buffer(bytes, effect)
    }

    /// 📐️ Quotes original character-data backing growth.
    pub fn xml_text_growth_demand(&self, bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        self.funded_xml_live()?;
        self.cursor.text_buffer_growth_demand(bytes)
    }

    /// 🎟️ Funds original character-data backing growth.
    pub fn grow_xml_text(&mut self, bytes: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        self.funded_xml_live()?;
        self.cursor.grow_text_buffer(bytes, effect)
    }

    /// 🧺️ Removes only an untouched, allocation-free tag owner under its inline transfer grant.
    pub fn discard_pristine_tag_accumulator(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if self.cancelled || self.taken || self.failure.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG funded XML owner is not active")); }
        if self.tag_capture.is_some() || !self.tag_accumulator.as_ref().is_some_and(XmlTagAccumulator::is_pristine) {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG tag owner is not pristine"));
        }
        let copy = std::mem::size_of::<Option<XmlTagAccumulator>>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        self.tag_accumulator = None;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })
    }


    /// 🧵️ Retains a completed XML document in this input under a pre-admitted handoff grant.
    pub fn advance_funded_input(&mut self, acknowledge: bool, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(SvgFundedInputTurn, semio_framework_value::RetainedCloneProgress), XmlTagCaptureError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        self.funded_tag_live().map_err(XmlTagCaptureError::Funding)?;
        let move_bytes = std::mem::size_of::<XmlDocument>() + std::mem::size_of::<Option<XmlDocument>>();
        let capture_bytes = std::mem::size_of::<Option<XmlTagCapture>>();
        let total = move_bytes.checked_add(capture_bytes).ok_or_else(|| XmlTagCaptureError::Funding(ValueError::literal(ValueRefusalKind::WorkLimit, "SVG input handoff extent overflow")))?;
        let grant = effect.grant();
        if grant.maximum_items < 2 || grant.maximum_copy_bytes < total || grant.maximum_depth == 0 || effect.remaining_work_units().map_err(XmlTagCaptureError::Funding)? < (capture_bytes as u64).saturating_add(1) {
            return Ok((SvgFundedInputTurn::Denied, RetainedCloneProgress::default()));
        }
        if !effect.performed(1).map_err(XmlTagCaptureError::Funding)? { return Ok((SvgFundedInputTurn::Denied, RetainedCloneProgress::default())); }
        let (turn, mut receipt) = self.cursor.advance_with_funded_tag_capture(&mut self.tag_capture, self.tag_accumulator.as_ref().expect("checked tag owner"), acknowledge, effect)?;
        match turn {
            XmlTagCaptureTurn::Advanced(XmlStackAdvance::Advanced(XmlCursorStep::Complete(document))) => {
                self.pending = Some(document);
                receipt.copied_items += 1;
                receipt.copied_bytes += move_bytes;
                Ok((SvgFundedInputTurn::Complete, receipt))
            }
            other => Ok((SvgFundedInputTurn::Yield(other), receipt)),
        }
    }

