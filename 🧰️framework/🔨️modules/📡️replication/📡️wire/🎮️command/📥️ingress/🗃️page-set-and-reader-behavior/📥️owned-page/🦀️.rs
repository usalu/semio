//! 📦️ Allocation, capture and retirement of owned command pages.

use super::*;

impl CommandPageSet {
    /// 🎟️ Quotes the actual retained page-set home and its exact initial page spine.
    pub fn source_admission_demand(declared:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind};
        if declared==0||declared>COMMAND_ARCHIVE_MAXIMUM_PAGES{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"command page declaration exceeds its fixed authority"))}
        Ok(RetirementDemand{copy_bytes:size_of::<Option<Self>>(),capacity_bytes:declared.checked_mul(size_of::<FixedCommandPage>()).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"command page spine extent overflow"))?,depth:1,..Default::default()})
    }
    /// 🌱️ Retains actual allocated backing before reporting a successful or refused admission receipt.
    pub fn admit_source_step(output:&mut Option<Self>,declared:usize,grant:semio_framework_value::RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneStep>{
        use semio_framework_value::{RetainedCloneStep as Step,RetainedCloneProgress as Progress,RetainedWorkOutcome as Turn,ValueError,ValueRefusalKind};
        use semio_framework_value::retained_clone::retained_clone_grant_admits;
        if output.is_some(){return Turn{result:Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"command page Source admission requires an empty destination")),work:0}}
        let demand=match Self::source_admission_demand(declared){Ok(demand)=>demand,Err(error)=>return Turn{result:Err(error),work:0}};
        if !retained_clone_grant_admits(grant,demand){return Turn{result:Ok(Step::Progress(Default::default())),work:0}}
        let mut pages=std::collections::VecDeque::new();
        if pages.try_reserve_exact(declared).is_err(){return Turn{result:Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"command page Source could not reserve its declared spine")),work:1}}
        let capacity=pages.capacity()*size_of::<FixedCommandPage>();
        *output=Some(Self{pages,declared,byte_len:0,generic_shape_valid:true,all_nonempty:true});
        let progress=Progress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:capacity,..Default::default()};
        if !progress.fits(grant){return Turn{result:Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"command page allocation exceeds its admitted Source extent").with_retained_progress(progress)),work:1}}
        Turn{result:Ok(Step::Complete(progress)),work:1}
    }
    /// 📏️ Prices caller clearing, the retained page slot and collection metadata without copying page bytes.
    pub fn source_capture_demand()->semio_framework_value::RetirementDemand{
        semio_framework_value::RetirementDemand{copy_bytes:size_of::<Option<(CommandPageCursor,FixedCommandPage)>>()+size_of::<FixedCommandPage>()+size_of::<Self>(),depth:1,..Default::default()}
    }
    /// 📥️ Captures the original page backing only after a real Source grant funds every actual metadata placement.
    pub fn capture_source_step(&mut self,input:&mut Option<(CommandPageCursor,FixedCommandPage)>,grant:semio_framework_value::RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneStep>{
        use semio_framework_value::{RetainedCloneStep as Step,RetainedCloneProgress as Progress,RetainedWorkOutcome as Turn,ValueError,ValueRefusalKind};
        use semio_framework_value::retained_clone::retained_clone_grant_admits;
        let Some((_,page))=input.as_ref()else{return Turn{result:Ok(Step::Complete(Default::default())),work:0}};
        let Some(bytes)=self.source_push_byte_len(page)else{return Turn{result:Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"command page Source has no slot or byte authority")),work:0}};
        let demand=Self::source_capture_demand();
        if !retained_clone_grant_admits(grant,demand){return Turn{result:Ok(Step::Progress(Default::default())),work:0}}
        let (_,page)=input.take().expect("checked command input remains present");
        self.push_validated(page,bytes);
        Turn{result:Ok(Step::Complete(Progress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1}
    }

    pub fn try_new(declared: usize) -> Result<Self, semio_framework_diagnostic::Fault> {
        if declared == 0 || declared > COMMAND_ARCHIVE_MAXIMUM_PAGES {
            return Err(semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new("plugin.command-page-count"), "a command page authority is declared for 1..=COMMAND_MAXIMUM_PAGES pages"));
        }
        let mut pages = std::collections::VecDeque::new();
        pages.try_reserve_exact(declared).map_err(|_| semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new("plugin.command-page-allocation"), "declared command page authority could not reserve its exact page slots"))?;
        Ok(Self { pages, declared, byte_len: 0, generic_shape_valid: true, all_nonempty: true })
    }

    /// 📏️ Contiguous bytes a `declared`-page authority reserves — what the reactor's footprint law
    /// compares against `semio_framework_trace::GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES`.
    pub const fn reservation_bytes(declared: usize) -> usize {
        declared * size_of::<FixedCommandPage>()
    }

    pub fn declared(&self) -> usize {
        self.declared
    }


    fn source_push_byte_len(&self,page:&FixedCommandPage)->Option<usize>{
        if self.pages.len()>=self.declared{return None}
        self.byte_len.checked_add(page.len()).filter(|total|*total<=COMMAND_ARCHIVE_MAXIMUM_BYTES)
    }
    fn checked_push_byte_len(&self,page:&FixedCommandPage)->Result<usize,semio_framework_diagnostic::Fault>{
        self.source_push_byte_len(page).ok_or_else(||semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework,semio_framework_diagnostic::FaultCode::new(if self.pages.len()>=self.declared{"plugin.command-page-count"}else{"plugin.command-byte-cap"}),if self.pages.len()>=self.declared{"command page authority is saturated"}else{"command exceeds the assembled host-answer authority a guest may be handed"}))
    }
    fn push_validated(&mut self,page:FixedCommandPage,byte_len:usize){
        if page.is_empty(){self.generic_shape_valid=false;self.all_nonempty=false}
        if self.pages.back().is_some_and(|previous|previous.len()!=COMMAND_PAGE_MAXIMUM_BYTES){self.generic_shape_valid=false}
        self.pages.push_back(page);self.byte_len=byte_len;
    }
    pub fn try_push(&mut self,page:FixedCommandPage)->Result<(),(semio_framework_diagnostic::Fault,FixedCommandPage)>{
        let byte_len=match self.checked_push_byte_len(&page){Ok(bytes)=>bytes,Err(fault)=>return Err((fault,page))};
        self.push_validated(page,byte_len);Ok(())
    }
    /// 📥️ Retains the actual caller page until every admission check has succeeded.
    pub fn try_push_input(&mut self,input:&mut Option<(CommandPageCursor,FixedCommandPage)>)->Result<Option<CommandPageCursor>,semio_framework_diagnostic::Fault>{
        let Some((_,page))=input.as_ref()else{return Ok(None)};
        let byte_len=self.checked_push_byte_len(page)?;
        let(cursor,page)=input.take().expect("validated command input remains present");
        self.push_validated(page,byte_len);Ok(Some(cursor))
    }

    pub fn len(&self) -> usize {
        self.pages.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pages.is_empty()
    }

    /// 📏️ Requires one full physical page of release capacity and returns logical payload credit.
    pub fn close_step(&mut self, maximum_bytes: usize) -> (bool, usize) {
        let Some(_) = self.pages.front() else {
            return (true, 0);
        };
        if COMMAND_PAGE_MAXIMUM_BYTES > maximum_bytes {
            return (false, 0);
        }
        let page = self.pages.pop_front().expect("fixed command page was present");
        let released = page.len();
        self.byte_len -= released;
        drop(page);
        (self.pages.is_empty(), released)
    }
}

impl CommandPageSet {
    /// 📏️ Quotes the original page transfer and its retained destination metadata.
    pub fn source_page_capture_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: size_of::<Option<FixedCommandPage>>() + size_of::<FixedCommandPage>() + size_of::<Self>(), depth: 1, ..Default::default() }
    }

    /// 📥️ Transfers a caller-owned page without manufacturing a transport cursor.
    pub fn capture_page_source_step(&mut self, input: &mut Option<FixedCommandPage>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome {
        let boundary = effect.performed_boundary();
        let result = self.capture_page_source(input, effect);
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("command page transfer retains its Work receipt") }
    }

    fn capture_page_source(&mut self, input: &mut Option<FixedCommandPage>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
        let Some(page) = input.as_ref() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        let bytes = self.source_push_byte_len(page).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "command page Source has no slot or byte authority"))?;
        let demand = Self::source_page_capture_demand();
        if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "command page transfer work refused")); }
        let page = input.take().expect("checked page remains present");
        self.push_validated(page, bytes);
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

}

impl PagedCommand {
    /// 📏️ Quotes the original page-set handoff and completed command home.
    pub fn source_page_seal_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: size_of::<Option<CommandPageSet>>() + size_of::<Option<Self>>() + size_of::<Self>(), depth: 1, ..Default::default() }
    }

    /// 🧾️ Transfers a complete original page set into a command under its actual effect.
    pub fn seal_page_source_step(input: &mut Option<CommandPageSet>, output: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome {
        let boundary = effect.performed_boundary();
        let result = Self::seal_page_source(input, output, effect);
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("command page seal retains its Work receipt") }
    }

    fn seal_page_source(input: &mut Option<CommandPageSet>, output: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
        if output.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "command source requires an empty destination")); }
        let pages = input.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "command source page set is absent"))?;
        if pages.is_empty() || pages.len() != pages.declared || !pages.generic_shape_valid {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "command source page set is incomplete or invalid"));
        }
        let kind = pages.pages.front().and_then(|page| page.as_slice().first()).copied().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "command source has no kind byte"))?;
        let demand = Self::source_page_seal_demand();
        if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "command source seal work refused")); }
        let pages = input.take().expect("checked page set remains present");
        *output = Some(Self { pages: pages.pages, byte_len: pages.byte_len, kind, metadata: 0, item_count: 0 });
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}
