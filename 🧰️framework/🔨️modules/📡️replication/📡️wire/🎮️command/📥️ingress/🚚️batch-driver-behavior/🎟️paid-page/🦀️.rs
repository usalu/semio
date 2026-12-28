//! 🎟️ A caller-funded offer of one retained batch page.
use super::*;

impl CommandBatchDriver {
    /// 📏️ Quotes the fixed page copy and cursor placements for the current offer.
    pub fn offered_source_demand(&self) -> Result<Option<semio_framework_value::RetirementDemand>, semio_framework_value::ValueError> {
        if self.faulted || self.waiting || self.batch.commands.is_empty() { return Ok(None); }
        let page = self.batch.pages.front().ok_or_else(|| semio_framework_value::ValueError::invariant("command batch lacks its retained page"))?;
        let mut demand = FixedCommandPage::copied_source_demand(page.len())?;
        demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<(CommandPageCursor, FixedCommandPage)>>() + size_of::<CommandPageCursor>() + size_of::<u32>() + size_of::<u8>())
            .ok_or_else(|| semio_framework_value::ValueError::invariant("command page offer quote overflow"))?;
        Ok(Some(demand))
    }

    /// 📥️ Produces a separate fixed page only after its allocation and cursor work are funded.
    pub fn offer_page_source_step(&mut self, output: &mut Option<(CommandPageCursor, FixedCommandPage)>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome {
        let boundary = effect.performed_boundary();
        let result = self.offer_page_source(output, effect);
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("command page offer retains its Work receipt") }
    }

    fn offer_page_source(&mut self, output: &mut Option<(CommandPageCursor, FixedCommandPage)>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
        if output.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "command page offer requires an empty destination")); }
        let Some(demand) = self.offered_source_demand()? else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        let page = self.batch.pages.front().expect("quoted page remains retained");
        let work = FixedCommandPage::copied_source_work(page.len())?.checked_add(1).ok_or_else(|| ValueError::invariant("command page offer work overflow"))?;
        if !effect.funds(demand, work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "command page cursor work refused")); }
        let mut copied = None;
        let turn = FixedCommandPage::admit_copied_source_step(&mut copied, page.as_slice(), effect);
        let progress = turn.result?.progress();
        if copied.is_none() { return Ok(RetainedCloneStep::Progress(progress)); }
        let command = self.batch.commands.front().expect("quoted command remains retained");
        let page_count = if self.admitted_page_count == 0 { command.page_count } else { self.admitted_page_count };
        let kind = if self.admitted_page_count == 0 { command.kind } else { self.admitted_kind };
        let cursor = CommandPageCursor {
            owner: self.owner, generation: self.batch.generation, command_index: self.command_index,
            command_count: u32::try_from(self.batch.commands.len()).unwrap_or(u32::MAX).saturating_add(self.command_index),
            instance: command.instance, seq: command.seq, kind, page_index: self.page_index,
            page_count, item_count: command.item_count, metadata: command.metadata,
        };
        self.admitted_page_count = page_count;
        self.admitted_kind = kind;
        *output = Some((cursor, copied.take().expect("funded page remains present")));
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: progress.retained_capacity_bytes, ..Default::default() }))
    }

    fn source_cursor_matches(&self, cursor: &CommandPageCursor, terminal: bool) -> bool {
        let Some(command) = self.batch.commands.front() else { return false; };
        let index = if terminal { self.page_index.saturating_add(command.remaining_pages) } else { self.page_index };
        cursor.owner == self.owner && cursor.generation == self.batch.generation && cursor.command_index == self.command_index
            && cursor.instance == command.instance && cursor.seq == command.seq && cursor.kind == self.admitted_kind
            && cursor.page_index == index && cursor.page_count == self.admitted_page_count
            && cursor.item_count == command.item_count && cursor.metadata == command.metadata
    }

    /// 📏️ Quotes the fixed backing and metadata of one acknowledged original page.
    pub fn accepted_source_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: size_of::<FixedCommandPage>() + size_of::<std::collections::VecDeque<FixedCommandPage>>() + size_of::<CommandBatchEntry>() + 2 * size_of::<usize>() + size_of::<u32>() + size_of::<bool>(), release_bytes: COMMAND_PAGE_MAXIMUM_BYTES, depth: 1, ..Default::default() }
    }

    /// ♻️ Releases an acknowledged original page only under its exact physical release effect.
    pub fn accept_page_source_step(&mut self, cursor: &CommandPageCursor, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome {
        let boundary = effect.performed_boundary();
        let result = self.accept_page_source(cursor, effect);
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("command page release retains its Work receipt") }
    }

    fn accept_page_source(&mut self, cursor: &CommandPageCursor, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
        if !self.source_cursor_matches(cursor, false) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "command page acknowledgement cursor is invalid")); }
        let command = self.batch.commands.front().ok_or_else(|| ValueError::invariant("command page acknowledgement lost its command"))?;
        if command.remaining_pages == 0 || self.batch.pages.is_empty() {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "command page acknowledgement has no retained page"));
        }
        let demand = Self::accepted_source_demand();
        if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "command page release work refused")); }
        let page = self.batch.pages.pop_front().expect("checked page remains retained");
        self.batch.bytes -= page.len();
        drop(page);
        let command = self.batch.commands.front_mut().expect("checked command remains retained");
        command.remaining_pages -= 1;
        self.page_index += 1;
        self.waiting = command.remaining_pages == 0;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: COMMAND_PAGE_MAXIMUM_BYTES, ..Default::default() }))
    }

    /// 📏️ Quotes the next physical cancellation step of the original batch owner.
    pub fn close_source_demand(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        use semio_framework_value::{RetirementDemand, ValueError};
        if let Some(command) = self.batch.commands.front() {
            if command.remaining_pages != 0 {
                let page = self.batch.pages.front().ok_or_else(|| ValueError::invariant("command batch close lost its original page"))?;
                if page.len() > self.batch.bytes { return Err(ValueError::invariant("command batch close byte count underflow")); }
                return Ok(RetirementDemand { copy_bytes: size_of::<FixedCommandPage>() + size_of::<std::collections::VecDeque<FixedCommandPage>>() + size_of::<CommandBatchEntry>() + size_of::<usize>() + size_of::<bool>(), release_bytes: COMMAND_PAGE_MAXIMUM_BYTES, depth: 1, ..Default::default() });
            }
            return Ok(RetirementDemand { copy_bytes: size_of::<std::collections::VecDeque<CommandBatchEntry>>() + size_of::<CommandBatchEntry>() + 2 * size_of::<u32>() + size_of::<u8>() + 2 * size_of::<bool>(), depth: 1, ..Default::default() });
        }
        if !self.batch.pages.is_empty() || self.batch.bytes != 0 { return Err(ValueError::invariant("command batch close has orphaned pages")); }
        let release_bytes = self.batch.commands.capacity().checked_mul(size_of::<CommandBatchEntry>()).and_then(|n| self.batch.pages.capacity().checked_mul(size_of::<FixedCommandPage>()).and_then(|p| n.checked_add(p))).ok_or_else(|| ValueError::invariant("command batch close extent overflow"))?;
        Ok(RetirementDemand { copy_bytes: if release_bytes == 0 { 0 } else { size_of::<std::collections::VecDeque<CommandBatchEntry>>() + size_of::<std::collections::VecDeque<FixedCommandPage>>() + size_of::<bool>() }, release_bytes, depth: 1, ..Default::default() })
    }

    /// 🧹️ Retires one original page, descriptor, or empty backing under its physical grant.
    pub fn close_source_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome {
        let boundary = effect.performed_boundary();
        let result = self.close_source(effect);
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("command batch close retains its Work receipt") }
    }

    fn close_source(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
        let demand = self.close_source_demand()?;
        if self.batch.commands.is_empty() && demand.release_bytes == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "command batch close work refused")); }
        self.faulted = true;
        if let Some(command) = self.batch.commands.front_mut() {
            if command.remaining_pages != 0 {
                let page = self.batch.pages.pop_front().expect("checked page remains retained");
                self.batch.bytes -= page.len();
                command.remaining_pages -= 1;
                drop(page);
            } else {
                self.batch.commands.pop_front();
                self.command_index = self.command_index.saturating_add(1);
                self.page_index = 0;
                self.admitted_page_count = 0;
                self.admitted_kind = 0;
                self.waiting = false;
            }
        } else {
            drop(std::mem::take(&mut self.batch.commands));
            drop(std::mem::take(&mut self.batch.pages));
        }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() };
        Ok(if self.batch.commands.is_empty() && self.batch.pages.is_empty() && self.batch.commands.capacity() == 0 && self.batch.pages.capacity() == 0 { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
    }

    /// 📏️ Quotes the original descriptor and possible last page on a terminal acknowledgement.
    pub fn terminal_source_demand(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        use semio_framework_value::{RetirementDemand, ValueError};
        let command = self.batch.commands.front().ok_or_else(|| ValueError::invariant("terminal command owner is absent"))?;
        if command.remaining_pages > 1 { return Err(ValueError::invariant("terminal command precedes its final page")); }
        if command.remaining_pages == 1 && self.batch.pages.front().is_none_or(|page| page.len() > self.batch.bytes) { return Err(ValueError::invariant("terminal command lost its final page")); }
        Ok(RetirementDemand {
            copy_bytes: size_of::<std::collections::VecDeque<CommandBatchEntry>>() + size_of::<CommandBatchEntry>() + 2 * size_of::<u32>() + size_of::<u8>() + size_of::<bool>()
                + if command.remaining_pages == 1 { size_of::<std::collections::VecDeque<FixedCommandPage>>() + size_of::<FixedCommandPage>() + size_of::<usize>() } else { 0 },
            release_bytes: if command.remaining_pages == 1 { COMMAND_PAGE_MAXIMUM_BYTES } else { 0 },
            depth: 1, ..Default::default()
        })
    }

    /// 🏁️ Applies the terminal witness and retires a final original page when it was not separately acknowledged.
    pub fn complete_command_source_step(&mut self, cursor: &CommandPageCursor, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome {
        let boundary = effect.performed_boundary();
        let result = self.complete_command_source(cursor, effect);
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("command terminal retains its Work receipt") }
    }

    fn complete_command_source(&mut self, cursor: &CommandPageCursor, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
        if !self.source_cursor_matches(cursor, true) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "command terminal cursor is invalid")); }
        let demand = self.terminal_source_demand()?;
        if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "command terminal work refused")); }
        if self.batch.commands.front().expect("checked terminal command remains retained").remaining_pages == 1 {
            let page = self.batch.pages.pop_front().expect("checked final page remains retained");
            self.batch.bytes -= page.len();
            drop(page);
        }
        self.batch.commands.pop_front();
        self.command_index = self.command_index.saturating_add(1);
        self.page_index = 0;
        self.admitted_page_count = 0;
        self.admitted_kind = 0;
        self.waiting = false;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
    }
}
