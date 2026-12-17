    /// 📐️ Quotes the initial bounded open-element stack backing without scanning or parsing the source.
    pub fn initial_open_stack_demand(&self, slots: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if !self.open.is_empty() || self.open.capacity() != 0 || self.phase != Phase::TrimStart || slots == 0 {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML open stack initial reservation requires a fresh cursor and nonzero slots"));
        }
        let capacity_bytes = slots.checked_mul(std::mem::size_of::<OpenElement>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML open stack extent overflow"))?;
        if capacity_bytes > 32768 { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "XML open stack reservation exceeds one page")); }
        Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Vec<OpenElement>>(), capacity_bytes, depth: 1, ..Default::default() })
    }

    /// 🎟️ Acquires one initial stack allocation only after the original capacity and work grants are admitted.
    pub fn reserve_initial_open_stack(&mut self, slots: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let demand = self.initial_open_stack_demand(slots)?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? == 0 { return Ok(Default::default()); }
        if effect.actual().is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML open stack allocation marker occupied")); }
        if !effect.performed(1)? { return Ok(Default::default()); }
        *effect.actual() = Some(0);
        if self.open.try_reserve_exact(slots).is_err() { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "XML open stack reservation failed")); }
        let actual = self.open.capacity().checked_mul(std::mem::size_of::<OpenElement>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML open stack actual extent overflow"))?;
        *effect.actual() = Some(actual);
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
        if actual > grant.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML allocator exceeded admitted stack capacity").with_retained_progress(progress)); }
        Ok(progress)
    }

    /// 📐️ Quotes replacement of a full original stack backing, including its copied and released bytes.
    pub fn open_stack_growth_demand(&self, slots: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if slots == 0 || self.open.is_empty() || self.open.len() != self.open.capacity() || self.phase != Phase::Content {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML open stack growth requires a full live stack and nonzero slots"));
        }
        let unit = std::mem::size_of::<OpenElement>();
        let old = self.open.capacity().checked_mul(unit).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML stack extent overflow"))?;
        let capacity_bytes = self.open.len().checked_add(slots).and_then(|n| n.checked_mul(unit)).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML stack growth extent overflow"))?;
        let copy_bytes = old.checked_add(std::mem::size_of::<Vec<OpenElement>>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML stack copy extent overflow"))?;
        if capacity_bytes > 32768 || copy_bytes > 32768 { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "XML open stack growth exceeds one page")); }
        Ok(semio_framework_value::RetirementDemand { copy_bytes, capacity_bytes, release_bytes: old, depth: 1, ..Default::default() })
    }

    /// 🎟️ Replaces the full stack backing only under original copy, allocation, release and work authority.
    pub fn grow_open_stack(&mut self, slots: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let demand = self.open_stack_growth_demand(slots)?;
        let work = u64::try_from(demand.copy_bytes).map_err(|_| ValueError::literal(ValueRefusalKind::WorkLimit, "XML stack copy work overflow"))?.max(1);
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < work { return Ok(Default::default()); }
        if effect.actual().is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML stack growth allocation marker occupied")); }
        if !effect.performed(work)? { return Ok(Default::default()); }
        *effect.actual() = Some(0);
        if self.open.try_reserve_exact(slots).is_err() { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "XML open stack growth failed")); }
        let actual = self.open.capacity().checked_mul(std::mem::size_of::<OpenElement>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML stack actual extent overflow"))?;
        *effect.actual() = Some(actual);
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, released_bytes: demand.release_bytes };
        if actual > grant.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML allocator exceeded admitted stack capacity").with_retained_progress(progress)); }
        Ok(progress)
    }

    /// 📐️ Quotes the initial original text buffer at the current character-data frontier.
    pub fn initial_text_buffer_demand(&self, bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        let source = &self.text[self.start..self.end];
        if self.phase != Phase::Content || self.open.is_empty() || self.content_text.is_some() || self.pos >= source.len() || source[self.pos..].starts_with('<') || bytes == 0 || bytes > 32768 {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML text reservation requires an unstarted character-data frontier and one bounded page"));
        }
        Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<ContentText>() + std::mem::size_of::<Option<ContentText>>(), capacity_bytes: bytes, depth: 1, ..Default::default() })
    }

    /// 🎟️ Creates the original text owner and backing only after the actual allocation grant is admitted.
    pub fn reserve_initial_text_buffer(&mut self, bytes: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let demand = self.initial_text_buffer_demand(bytes)?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? == 0 { return Ok(Default::default()); }
        if effect.actual().is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML text allocation marker occupied")); }
        if !effect.performed(1)? { return Ok(Default::default()); }
        self.content_text = Some(ContentText { start: self.pos, entity: None, text: String::new() });
        *effect.actual() = Some(0);
        let text = &mut self.content_text.as_mut().expect("original XML text owner remains resident").text;
        if text.try_reserve_exact(bytes).is_err() {
            return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "XML text reservation failed").with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        }
        let actual = text.capacity();
        *effect.actual() = Some(actual);
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
        if actual > grant.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML allocator exceeded admitted text capacity").with_retained_progress(progress)); }
        Ok(progress)
    }

    /// 📐️ Quotes replacement of the original character-data backing by a bounded larger allocation.
    pub fn text_buffer_growth_demand(&self, bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        let text = self.content_text.as_ref().filter(|_| self.phase == Phase::Content).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML text growth requires a live text owner"))?;
        let old = text.text.capacity();
        let capacity_bytes = old.checked_add(bytes).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML text growth extent overflow"))?;
        let copy_bytes = old.checked_add(std::mem::size_of::<String>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML text copy extent overflow"))?;
        if bytes == 0 || capacity_bytes > 32768 || copy_bytes > 32768 { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "XML text growth requires a nonzero bounded page")); }
        Ok(semio_framework_value::RetirementDemand { copy_bytes, capacity_bytes, release_bytes: old, depth: 1, ..Default::default() })
    }

    /// 🎟️ Replaces the text backing only after original copy, allocation, release and work authority is admitted.
    pub fn grow_text_buffer(&mut self, bytes: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let demand = self.text_buffer_growth_demand(bytes)?;
        let work = u64::try_from(demand.copy_bytes).map_err(|_| ValueError::literal(ValueRefusalKind::WorkLimit, "XML text copy work overflow"))?.max(1);
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < work { return Ok(Default::default()); }
        if effect.actual().is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML text growth allocation marker occupied")); }
        if !effect.performed(work)? { return Ok(Default::default()); }
        let text = &mut self.content_text.as_mut().expect("funded XML text owner remains resident").text;
        let additional = demand.capacity_bytes - text.len();
        *effect.actual() = Some(0);
        if text.try_reserve_exact(additional).is_err() { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "XML text growth failed")); }
        let actual = text.capacity();
        *effect.actual() = Some(actual);
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, released_bytes: demand.release_bytes };
        if actual > grant.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML allocator exceeded admitted text capacity").with_retained_progress(progress)); }
        Ok(progress)
    }

    /// 🚦️ Routes an opening tag into a bounded source-range capture before the eager parser can run.
    pub fn advance_with_tag_capture(&mut self, capture: &mut Option<XmlTagCapture>, acknowledge: bool, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(XmlTagCaptureTurn, semio_framework_value::RetainedCloneProgress), XmlTagCaptureError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let source = &self.text[self.start..self.end];
        let rest = &source[self.pos..];
        let opening = self.phase == Phase::Content && self.content_text.is_none() && rest.starts_with('<') && !rest.starts_with("</") && (self.open.is_empty() || (!rest.starts_with("<![CDATA[") && !rest.starts_with("<!--") && !rest.starts_with("<?")));
        if capture.is_none() && !opening {
            return self.advance_with_reserved_open_stack(1).map(|step| (XmlTagCaptureTurn::Advanced(step), RetainedCloneProgress::default())).map_err(XmlTagCaptureError::Parser);
        }
        if let Some(scan) = capture.as_ref() {
            if scan.start() != self.pos || !scan.belongs_to(source) { return Err(XmlTagCaptureError::Funding(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML tag capture frontier moved"))); }
            if let Some(item) = scan.pending() {
                if !acknowledge { return Ok((XmlTagCaptureTurn::Item(item), RetainedCloneProgress::default())); }
            } else if acknowledge {
                return Err(XmlTagCaptureError::Funding(ValueError::literal(ValueRefusalKind::InvariantViolated, "no XML tag item to acknowledge")));
            }
        } else if acknowledge {
            return Err(XmlTagCaptureError::Funding(ValueError::literal(ValueRefusalKind::InvariantViolated, "no XML tag capture to acknowledge")));
        }
        let bytes = std::mem::size_of::<Option<XmlTagCapture>>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || effect.remaining_work_units().map_err(XmlTagCaptureError::Funding)? < bytes as u64 {
            return Ok((XmlTagCaptureTurn::Denied, RetainedCloneProgress::default()));
        }
        if !effect.performed(bytes as u64).map_err(XmlTagCaptureError::Funding)? { return Ok((XmlTagCaptureTurn::Denied, RetainedCloneProgress::default())); }
        let scan = capture.get_or_insert_with(|| XmlTagCapture::new(self.pos, source));
        let turn = if acknowledge {
            scan.acknowledge();
            XmlTagCaptureTurn::Scanned
        } else {
            match scan.step(source) {
                Ok(Some(item)) => XmlTagCaptureTurn::Item(item),
                Ok(None) => XmlTagCaptureTurn::Scanned,
                Err(error) => XmlTagCaptureTurn::Malformed(error),
            }
        };
        Ok((turn, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }

    /// 📦️ Publishes a fully retained tag only into already funded original slots.
    pub fn commit_captured_tag(&mut self, capture: &mut Option<XmlTagCapture>, accumulator: &mut Option<XmlTagAccumulator>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(XmlTagCommitTurn, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let scan = capture.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML tag capture absent"))?;
        let owner = accumulator.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML tag accumulator absent"))?;
        let (end, empty) = owner.end.ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML tag accumulator incomplete"))?;
        if scan.start() != self.pos || !scan.belongs_to(&self.text[self.start..self.end]) || owner.source_identity != Some(scan.identity()) || scan.pending() != Some(XmlTagItem::End { end, empty }) || owner.pending.is_some() || !owner.attr_name.is_empty() || owner.attr_name.capacity() != 0 || !owner.attr_value.is_empty() || owner.attr_value.capacity() != 0 || owner.entity.is_some() || owner.entity_number.is_some() {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML captured tag ownership is inconsistent"));
        }
        if !empty && self.open.len() == self.open.capacity() { return Ok((XmlTagCommitTurn::NeedsOpenSlot, Default::default())); }
        if empty && self.open.last().is_some_and(|parent| parent.children.len() == parent.children.capacity()) { return Ok((XmlTagCommitTurn::NeedsChildSlot, Default::default())); }
        let copy = std::mem::size_of::<XmlTagAccumulator>() + std::mem::size_of::<OpenElement>() + std::mem::size_of::<XmlNode>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok((XmlTagCommitTurn::Denied, Default::default())); }
        if !effect.performed(copy as u64)? { return Ok((XmlTagCommitTurn::Denied, Default::default())); }
        let XmlTagAccumulator { name, attrs, attr_name: _, attr_value: _, pending: _, pos: _, entity: _, entity_number: _, end: _, source_identity: _, name_done: _, last: _ } = accumulator.take().expect("checked XML tag owner");
        *capture = None;
        self.pos = end;
        if empty { self.attach(XmlNode::Element { name, attrs, children: Vec::new() }); }
        else { self.open.push(OpenElement { name, attrs, children: Vec::new() }); }
        Ok((XmlTagCommitTurn::Committed, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
    }

    /// 📥️ Transfers only the current captured range into the original accumulator under its grant.
    pub fn queue_captured_tag_item(&self, capture: &Option<XmlTagCapture>, accumulator: &mut XmlTagAccumulator, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(bool, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let scan = capture.as_ref().filter(|scan| scan.start() == self.pos && scan.belongs_to(&self.text[self.start..self.end])).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML tag capture frontier absent"))?;
        let item = scan.pending().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML captured item absent"))?;
        let copy = std::mem::size_of::<XmlTagAccumulator>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok((false, Default::default())); }
        if !effect.performed(copy as u64)? { return Ok((false, Default::default())); }
        if !accumulator.queue(item, scan.identity()) { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML captured item is out of order")); }
        Ok((true, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
    }

    /// 🧵️ Builds the current captured item from this cursor's original source.
    pub fn advance_tag_accumulator(&self, capture: &Option<XmlTagCapture>, accumulator: &mut XmlTagAccumulator, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(XmlTagBuildTurn, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        let scan = capture.as_ref().filter(|scan| scan.start() == self.pos).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML tag capture frontier absent"))?;
        if accumulator.source_identity != Some(scan.identity()) || scan.pending() != accumulator.pending || accumulator.pending.is_none() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML tag accumulator lost its captured item")); }
        accumulator.advance(&self.text[self.start..self.end], effect)
    }

    /// 🔒️ Acknowledges a capture only after this accumulator has retained the exact item.
    pub fn advance_with_funded_tag_capture(&mut self, capture: &mut Option<XmlTagCapture>, accumulator: &XmlTagAccumulator, acknowledge: bool, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(XmlTagCaptureTurn, semio_framework_value::RetainedCloneProgress), XmlTagCaptureError> {
        if acknowledge {
            let item = capture.as_ref().and_then(XmlTagCapture::pending);
            if item.is_none() || item != accumulator.last || accumulator.pending.is_some() {
                return Err(XmlTagCaptureError::Funding(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "XML tag item has not been retained")));
            }
        }
        self.advance_with_tag_capture(capture, acknowledge, effect)
    }

    fn pending_child_parent(&self) -> Option<usize> {
        if self.phase != Phase::Content || self.open.is_empty() { return None; }
        let source = &self.text[self.start..self.end];
        let rest = &source[self.pos..];
        if let Some(text) = self.content_text.as_ref() {
            if text.entity.is_some() { return None; }
            let character = rest.chars().next();
            let ends = match character {
                None | Some('<') => true,
                Some('&') => false,
                Some(c) => source[self.pos + c.len_utf8()..].starts_with('<') || self.pos + c.len_utf8() == source.len(),
            };
            return ends.then_some(self.open.len() - 1);
        }
        if rest.starts_with("</") { return self.open.len().checked_sub(2); }
        rest.starts_with('<').then_some(self.open.len() - 1)
    }

    /// 📐️ Quotes one bounded child backing replacement for the exact pending insertion parent.
    pub fn child_growth_demand(&self, slots: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        let index = self.pending_child_parent().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML child insertion frontier is absent"))?;
        let children = &self.open[index].children;
        if slots == 0 || children.len() != children.capacity() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML child growth requires a full child vector")); }
        let unit = std::mem::size_of::<XmlNode>();
        let old = children.capacity().checked_mul(unit).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML child extent overflow"))?;
        let capacity_bytes = children.len().checked_add(slots).and_then(|n| n.checked_mul(unit)).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML child growth extent overflow"))?;
        let copy_bytes = old.checked_add(std::mem::size_of::<Vec<XmlNode>>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML child copy extent overflow"))?;
        if capacity_bytes > 32768 || copy_bytes > 32768 { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "XML child growth exceeds one page")); }
        Ok(semio_framework_value::RetirementDemand { copy_bytes, capacity_bytes, release_bytes: old, depth: 1, ..Default::default() })
    }

    /// 🎟️ Funds and performs the selected child backing replacement without consuming the pending token.
    pub fn grow_pending_children(&mut self, slots: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let demand = self.child_growth_demand(slots)?;
        let work = u64::try_from(demand.copy_bytes).map_err(|_| ValueError::literal(ValueRefusalKind::WorkLimit, "XML child copy work overflow"))?.max(1);
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < work { return Ok(Default::default()); }
        if effect.actual().is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML child allocation marker occupied")); }
        if !effect.performed(work)? { return Ok(Default::default()); }
        let index = self.pending_child_parent().expect("funded XML child frontier remains stable");
        let children = &mut self.open[index].children;
        *effect.actual() = Some(0);
        if children.try_reserve_exact(slots).is_err() { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "XML child backing reservation failed")); }
        let actual = children.capacity().checked_mul(std::mem::size_of::<XmlNode>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "XML child actual extent overflow"))?;
        *effect.actual() = Some(actual);
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, released_bytes: demand.release_bytes };
        if actual > grant.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML allocator exceeded admitted child capacity").with_retained_progress(progress)); }
        Ok(progress)
    }

    /// 🚧️ Advances at most one parser turn and refuses an open-frame push until its stack slot is funded.
    pub fn advance_with_reserved_open_stack(&mut self, budget: usize) -> Result<XmlStackAdvance, String> {
        if budget == 0 { return Ok(XmlStackAdvance::NoWork); }
        if self.phase == Phase::Content && !self.open.is_empty() {
            let source = &self.text[self.start..self.end];
            if let Some(text) = self.content_text.as_ref() {
                let character = source[self.pos..].chars().next();
                let needed = if text.entity.is_some() { usize::from(character == Some(';')) * 4 } else { character.filter(|c| *c != '<' && *c != '&').map_or(0, char::len_utf8) };
                if text.text.capacity().saturating_sub(text.text.len()) < needed { return Ok(XmlStackAdvance::NeedsTextCapacity); }
            } else if self.pos < source.len() && !source[self.pos..].starts_with('<') {
                return Ok(XmlStackAdvance::NeedsTextBuffer);
            }
        }
        if self.phase == Phase::Content && self.content_text.is_none() && self.open.len() == self.open.capacity() {
            let source = &self.text[self.start..self.end];
            let rest = &source[self.pos..];
            let opening = if self.open.is_empty() {
                rest.starts_with('<') && !rest.starts_with("</")
            } else {
                rest.starts_with('<') && !rest.starts_with("</") && !rest.starts_with("<![CDATA[") && !rest.starts_with("<!--") && !rest.starts_with("<?")
            };
            if opening { return Ok(XmlStackAdvance::NeedsOpenSlot); }
        }
        if self.pending_child_parent().is_some_and(|index| self.open[index].children.len() == self.open[index].children.capacity()) { return Ok(XmlStackAdvance::NeedsChildSlot); }
        self.advance(1).map(XmlStackAdvance::Advanced)
    }
