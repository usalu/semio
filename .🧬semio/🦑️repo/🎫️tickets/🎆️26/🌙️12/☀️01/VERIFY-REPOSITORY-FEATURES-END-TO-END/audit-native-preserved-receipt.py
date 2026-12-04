"""🧪 Exercise actual native receipt recovery over independently controlled Post decisions."""
from pathlib import Path
import shutil
import subprocess
import tempfile

ticket = Path(__file__).parent
frame = Path('🧰️framework/🔨️modules/🌱️value/🛬️decode/🏭️construction/📦️effect/🧳️frame/🦀️.rs')
source = frame.read_text()
start = source.index(' pub fn recover_receipt_with_preservation')
end = source.index(' /// 📦️ Stages', start)
driver = (frame.parent / '🎛️driver' / '🦀️.rs').read_text()
assert 'frame.receipt_with_preservation(self,retain_receipt)' in driver
assert 'frame.recover_receipt_with_preservation(self,retain_receipt)' in driver
assert 'if frame.has_refused_receipt(){frame.finish_child_work_for_payout(self)?}' in driver

rust = r'''
extern crate self as semio_framework_value_control_contract;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OriginalConstructionAcceptStatus { Accepted, Refused }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OriginalConstructionPhase { AcceptStarted, Settled }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NativeReceivingEffectPhase { ReceiptStarted, Settled }

#[derive(Debug)]
pub struct ValueError(&'static str);

struct Action {
    phase: OriginalConstructionPhase,
    recorded: Option<OriginalConstructionAcceptStatus>,
}

impl Action {
    fn phase(&self) -> OriginalConstructionPhase { self.phase }
    fn recorded_accept_status(&self) -> Option<OriginalConstructionAcceptStatus> { self.recorded }
    fn progress(&self) -> Option<usize> { Some(12) }
}

pub trait NativeReceivingEffectHost {
    fn decision(&self) -> Option<OriginalConstructionAcceptStatus>;
    fn called(&mut self, finished: bool);
}

struct Recipient<'a, H: ?Sized>(&'a mut H);

impl<H: NativeReceivingEffectHost + ?Sized> Recipient<'_, H> {
    fn identity(&self) -> usize { 3 }
    fn recover_accept(&mut self, action: &mut Action) -> Result<Option<OriginalConstructionAcceptStatus>, ValueError> {
        self.0.called(false);
        let decision = self.0.decision();
        if decision.is_some() {
            action.phase = OriginalConstructionPhase::Settled;
            action.recorded = decision;
        }
        Ok(decision)
    }
    fn finish_refused(&mut self, action: &mut Option<Action>) -> Result<ValueError, ValueError> {
        assert_eq!(action.take().unwrap().recorded, Some(OriginalConstructionAcceptStatus::Refused));
        self.0.called(true);
        Ok(ValueError("refused"))
    }
}

#[derive(Default)]
struct Primary { receipt_refusal: Option<ValueError> }

struct Frame {
    phase: NativeReceivingEffectPhase,
    recipient: Option<usize>,
    action: Option<Action>,
    settled_progress: usize,
    receipt_primary: Primary,
}

impl Frame {
    fn new() -> Self {
        Self {
            phase: NativeReceivingEffectPhase::ReceiptStarted, recipient: Some(3),
            action: Some(Action { phase: OriginalConstructionPhase::AcceptStarted, recorded: None }),
            settled_progress: 0, receipt_primary: Default::default(),
        }
    }

    fn invalid(reason: &'static str) -> ValueError { ValueError(reason) }

    fn recipient<H: NativeReceivingEffectHost + ?Sized>(control: &mut H) -> Result<Recipient<'_, H>, ValueError> {
        Ok(Recipient(control))
    }

    SOURCE
}

struct Host { reply: Option<OriginalConstructionAcceptStatus>, checks: usize, finishes: usize }

impl NativeReceivingEffectHost for Host {
    fn decision(&self) -> Option<OriginalConstructionAcceptStatus> { self.reply }
    fn called(&mut self, finished: bool) {
        if finished { self.finishes += 1 } else { self.checks += 1 }
    }
}

fn main() {
    use OriginalConstructionAcceptStatus::*;
    use NativeReceivingEffectPhase as Phase;
    for preserve in [false, true] {
        let mut frame = Frame::new();
        let mut host = Host { reply: None, checks: 0, finishes: 0 };
        assert!(!frame.recover_receipt_with_preservation(&mut host, preserve).unwrap());
        host.reply = Some(Refused);
        assert!(frame.recover_receipt_with_preservation(&mut host, preserve).unwrap());
        assert_eq!(host.checks, 2);
        if preserve {
            assert_eq!(frame.phase, Phase::ReceiptStarted);
            assert_eq!(frame.action.as_ref().unwrap().recorded, Some(Refused));
            assert!(frame.receipt_primary.receipt_refusal.is_none());
            assert!(frame.recover_receipt_with_preservation(&mut host, preserve).unwrap());
            assert_eq!((host.checks, host.finishes), (2, 0));
        } else {
            assert_eq!(frame.phase, Phase::Settled);
            assert!(frame.action.is_none());
            assert_eq!(frame.receipt_primary.receipt_refusal.unwrap().0, "refused");
            assert_eq!(host.finishes, 1);
            assert_eq!(frame.settled_progress, 12);
        }
        let mut frame = Frame::new();
        let mut host = Host { reply: Some(Accepted), checks: 0, finishes: 0 };
        assert!(frame.recover_receipt_with_preservation(&mut host, preserve).unwrap());
        assert_eq!(frame.phase, Phase::Settled);
        assert_eq!(frame.action.as_ref().unwrap().recorded, Some(Accepted));
        assert_eq!((host.checks, host.finishes), (1, 0));
    }
    println!("Actual Post recovery retained a preserved refusal and did not invoke the recipient again");
}
'''.replace('SOURCE', source[start:end])

with tempfile.TemporaryDirectory(dir=ticket / '🗑️generated') as folder:
    main = Path(folder) / 'law.rs'
    binary = main.with_name('law')
    main.write_text(rust)
    subprocess.run([shutil.which('rustc'), '--edition=2021', str(main), '-o', str(binary)], check=True, timeout=30)
    subprocess.run([str(binary)], check=True, timeout=10)
