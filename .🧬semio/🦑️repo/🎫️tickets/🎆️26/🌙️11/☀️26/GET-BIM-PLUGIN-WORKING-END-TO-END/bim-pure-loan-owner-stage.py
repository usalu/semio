from pathlib import Path
from difflib import unified_diff
from hashlib import sha256
root=Path(__file__).resolve().parents[7]
p=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧩️command-decode/🧾️command-owner/🦀️.rs')
before=(root/p).read_text()
s=before
def replace(old,new):
 global s
 assert s.count(old)==1,(old,s.count(old))
 s=s.replace(old,new)
replace('pub struct DecodedAppCommandOwner {','''struct OriginalPureLoanState {
    id: u64,
    binding: semio_framework_job::OriginalSourceBinding,
    decoder: (semio_framework_value::retained_clone::NativeAllocationIdentity, u64),
}

/// 🪪️ A borrowed immutable PureCommand issued only by its decoded owner.
pub struct OriginalPureCommandLoan<'a> { owner: &'a DecodedAppCommandOwner, id: u64 }
impl OriginalPureCommandLoan<'_> {
    pub fn identity(&self) -> u64 { self.id }
    pub fn fields(&self) -> (&[u8], &[u8]) {
        match self.owner.command.as_ref() {
            Some(AppCommand::PureCommand { command, head, .. }) => (command, head),
            _ => unreachable!("a loan retains its original PureCommand"),
        }
    }
}

pub struct DecodedAppCommandOwner {
    pure_loan: Option<OriginalPureLoanState>,''')
replace('    pub(in super::super) command: Option<AppCommand>,','    command: Option<AppCommand>,')
replace('Self { command: Some(command), close_stage: 0,','Self { pure_loan: None, command: Some(command), close_stage: 0,')
replace('pub fn original_command_mut(&mut self) -> Option<&mut AppCommand> { self.command.as_mut() }','''pub fn original_command_mut(&mut self) -> Option<&mut AppCommand> {
        if self.pure_loan.is_some() { None } else { self.command.as_mut() }
    }

    /// 🎟️ Admits a single exact command witness under its original source and decoder recipient.
    pub fn admit_pure_loan(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::retained_clone_grant_admits};
        if !matches!(self.command.as_ref(), Some(AppCommand::PureCommand { .. })) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "pure command witness requires its decoded PureCommand owner").into());
        }
        let decoder = cx.native_receiving_identity().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "pure command witness requires its original decoder"))?;
        if let Some(state) = self.pure_loan.as_ref() {
            if !state.binding.matches(cx) || state.decoder != decoder { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "pure command witness changed its original source").into()); }
            return Ok(true);
        }
        let copy = size_of::<Option<OriginalPureLoanState>>();
        let demand = RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() };
        if cx.should_yield() || cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?;
        cx.consume_fuel(1);
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let id = NEXT.fetch_update(std::sync::atomic::Ordering::Relaxed, std::sync::atomic::Ordering::Relaxed, |id| id.checked_add(1)).map_err(|_| ValueError::literal(ValueRefusalKind::OwnershipLimit, "pure command witness identities exhausted"))?;
        self.pure_loan = Some(OriginalPureLoanState { id, binding: semio_framework_job::OriginalSourceBinding::borrow(cx), decoder });
        Ok(true)
    }

    /// 🧷️ Borrows only the immutable command pinned by this original source.
    pub fn pure_loan(&self, cx: &semio_framework_job::StepContext<'_>) -> Result<OriginalPureCommandLoan<'_>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        let state = self.pure_loan.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "pure command witness is not admitted"))?;
        if !state.binding.matches(cx) || cx.native_receiving_identity() != Some(state.decoder) { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "pure command witness changed its original source").into()); }
        Ok(OriginalPureCommandLoan { owner: self, id: state.id })
    }

    /// ♻️ Returns witness custody before the decoded command may retire.
    pub fn close_pure_loan(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::retained_clone_grant_admits};
        let Some(state) = self.pure_loan.as_ref() else { return Ok(true) };
        if !state.binding.matches(cx) || cx.native_receiving_identity() != Some(state.decoder) { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "pure command witness retirement changed its original source").into()); }
        let copy = size_of::<Option<OriginalPureLoanState>>();
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() }) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?; cx.consume_fuel(1);
        self.pure_loan = None; Ok(true)
    }''')
replace('let grant=cx.retained_grant();if cx.retirement_should_yield(){return Ok(false)}','let grant=cx.retained_grant();if cx.retirement_should_yield()||self.pure_loan.is_some(){return Ok(false)}')
replace('''        self.command.take()
    }

    pub fn close_step''','''        if self.pure_loan.is_some() { None } else { self.command.take() }
    }

    pub fn close_step''')
replace('        if self.archive_parent_pages.is_some() || self.archive_parent_close.is_some() { return (false,0,0) }','        if self.pure_loan.is_some() || self.archive_parent_pages.is_some() || self.archive_parent_close.is_some() { return (false,0,0) }')
replace('self.command.is_none()&&self.original_close.is_none()','self.pure_loan.is_none()&&self.command.is_none()&&self.original_close.is_none()')
parts=[(p,before,s)]
for path,old,new in [
 (Path('🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🦀️.rs'), 'pub use command_decode::{DecodedAppCommandOwner, PagedAppCommandDecodeCursor};', 'pub use command_decode::{DecodedAppCommandOwner, OriginalPureCommandLoan, PagedAppCommandDecodeCursor};'),
 (Path('🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs'), 'ChildPackEntry, DecodedAppCommandOwner, DocumentArchiveArtifactRef,', 'ChildPackEntry, DecodedAppCommandOwner, OriginalPureCommandLoan, DocumentArchiveArtifactRef,'),
]:
 data=(root/path).read_text()
 assert data.count(old)==1,(str(path),data.count(old))
 parts.append((path,data,data.replace(old,new)))
test=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧩️command-decode/🎟️original/🧪️tests/🦀️.rs')
test_before=(root/test).read_text()
parts.append((test,test_before,test_before+Path(__file__).with_name('bim-pure-loan-owner-fixture.rs').read_text()))
vector=test.parent/'🧫️pure-loan.json'
assert not (root/vector).exists()
parts.append((vector,'',Path(__file__).with_name('bim-pure-loan.vectors.json').read_text()))
out=Path(__file__).with_name('bim-pure-loan-owner.patch')
out.write_text(''.join(''.join(unified_diff(a.splitlines(True),b.splitlines(True),fromfile='a/'+str(path),tofile='b/'+str(path))) for path,a,b in parts))
print(sha256(out.read_bytes()).hexdigest())
