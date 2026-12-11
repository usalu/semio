from pathlib import Path
import json
import sys

ticket = Path(__file__).parent
live = Path(sys.argv[1])
frozen = Path(sys.argv[2])
export = Path(sys.argv[3])
framework = Path("🧰️framework/🔨️modules/🧵️job")
ownership = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏛️ownership/⚠️failure/🦀️.rs")


def block(file, start, end):
    source = file.read_text()
    begin = source.index(start)
    return source[begin:source.index(end, begin) + len(end)]


def close_frames(root, suffix=""):
    gbxml = block(root / export / "🌿️gbxml/🦀️.rs", "    fn close_step(&mut self, cx:", "\n    }")
    ifc = block(root / export / "🦀️.rs", "    fn close_storeys(&mut self, cx:", "\n    }")
    return gbxml.replace("fn close_step(", f"fn close_step{suffix}(", 1), ifc.replace("fn close_storeys(", f"fn close_storeys{suffix}(", 1)


def progress(values):
    keys = "copied_items copied_bytes retained_capacity_bytes released_bytes".split()
    return "P{" + ",".join(f"{key}:{value}" for key, value in zip(keys, values, strict=True)) + "}"


prefix = """
#[derive(Copy, Clone, Default, PartialEq, Eq, Debug)]
pub struct RetainedCloneProgress {
    copied_items: usize,
    copied_bytes: usize,
    retained_capacity_bytes: usize,
    released_bytes: usize,
}
type P = RetainedCloneProgress;
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum ValueRefusalKind { InvariantViolated }
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
struct ValueError(P);
impl ValueError {
    fn invariant(_: &str) -> Self { Self(P::default()) }
    fn literal(_: ValueRefusalKind, _: &str) -> Self { Self(P::default()) }
    fn with_retained_progress(self, progress: P) -> Self { Self(progress) }
}
type OriginalTurnFailure = ValueError;
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum InteractiveJobCloseStep {
    Pending { progress: P },
    Blocked,
    Complete { progress: P },
}
impl InteractiveJobCloseStep {
    fn progress(self) -> P {
        match self { Self::Pending { progress } | Self::Complete { progress } => progress, Self::Blocked => P::default() }
    }
}
#[derive(Copy, Clone)]
struct Grant { maximum_copy_bytes: usize }
struct StepContext<'a> { retained: &'a mut P, reserved: &'a mut P }
impl StepContext<'_> {
    fn retained_progress(&self) -> P { *self.retained }
    fn reserved_return_progress(&self) -> P { *self.reserved }
    fn retained_grant(&self) -> Grant { Grant { maximum_copy_bytes: 4096 } }
    $fresh
}
mod semio_framework_job_return_budget {
    use super::P;
    $subtract
}

struct Child { after: P, reserved_after: P, done: bool, failure: Option<ValueError> }
impl Child {
    fn terminal_is_empty(&self) -> bool { self.done }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, ValueError> {
        if let Some(error) = self.failure { return Err(error); }
        *cx.retained = self.after;
        *cx.reserved = self.reserved_after;
        self.done = true;
        Ok(true)
    }
}
struct Effect;
impl Effect { fn grant(&self) -> Grant { Grant { maximum_copy_bytes: 4096 } } }
struct Owners;
impl Owners {
    fn step(&mut self, _: usize, _: &mut Effect) -> Result<InteractiveJobCloseStep, ValueError> {
        Ok(InteractiveJobCloseStep::Pending { progress: P::default() })
    }
}
mod semio_framework_job {
    use super::{Effect, InteractiveJobCloseStep, StepContext, ValueError};
    pub(super) fn close_original_effect_step(
        _: &mut StepContext<'_>,
        _: (),
        close: impl FnOnce(&mut Effect) -> Result<InteractiveJobCloseStep, ValueError>,
    ) -> Result<InteractiveJobCloseStep, ValueError> { close(&mut Effect) }
}
struct GbxmlExportWork { original: Child, owners: Owners, closing: bool }
impl GbxmlExportWork {
    fn close_demand(&self, _: usize) -> Result<(), ValueError> { Ok(()) }
    $gbxml
    $gbxml_old
}
struct ModelExportWork { original_storeys: Child }
fn original_failure(error: ValueError) -> ValueError { error }
impl ModelExportWork {
    $ifc
    $ifc_old
}
$outer_net
$outer_unposted
"""

gbxml, ifc = close_frames(live)
gbxml_old, ifc_old = close_frames(frozen, "_c04")
snippets = {
    "$fresh": block(live / framework / "⏱️context/🦀️.rs", "    pub fn fresh_retained_progress_since(", "\n    }"),
    "$subtract": next(line for line in (live / framework / "📬️outcome/🪙️budget/🦀️.rs").read_text().splitlines() if line.startswith("pub fn source_fresh_progress(")),
    "$gbxml_old": gbxml_old,
    "$ifc_old": ifc_old,
    "$gbxml": gbxml,
    "$ifc": ifc,
    "$outer_net": block(live / ownership, "pub fn original_lifecycle_net_after(", "\n}"),
    "$outer_unposted": block(live / ownership, "pub fn original_lifecycle_unposted(", "\n}"),
}
for label, text in snippets.items():
    prefix = prefix.replace(label, text)

fixture = json.loads((ticket / "gbxml-close-receipt-fixture.json").read_text())
cases = "\n".join(
    "(" + ",".join([json.dumps(case["name"]), *(progress(case[key]) for key in ("before", "after", "reservedBefore", "reservedAfter", "whole"))]) + "),"
    for case in fixture["cases"] if case["valid"]
)
check = """
#[test]
fn actual_export_method_bodies_preserve_nested_receipts_with_no_second_debit() {
    for (name, before, after, reserved_before, reserved_after, expected) in [
        $cases
    ] {
        for old in [false, true] {
            for gbxml in [false, true] {
                let (mut current, mut reserved) = (before, reserved_before);
                let mut cx = StepContext { retained: &mut current, reserved: &mut reserved };
                let original = Child { after, reserved_after, done: false, failure: None };
                let step = if gbxml {
                    let mut work = GbxmlExportWork { original, owners: Owners, closing: true };
                    if old { work.close_step_c04(&mut cx) } else { work.close_step(&mut cx) }
                } else {
                    let mut work = ModelExportWork { original_storeys: original };
                    if old { work.close_storeys_c04(&mut cx) } else { work.close_storeys(&mut cx) }
                }.unwrap();
                assert_eq!(matches!(step, InteractiveJobCloseStep::Pending { .. }), gbxml, "{name}");
                assert_eq!(step.progress(), if old { P::default() } else { expected }, "{name}");
                let after = original_lifecycle_net_after(cx.retained_progress(), reserved_before, cx.reserved_return_progress());
                let adopted = original_lifecycle_unposted(step.progress(), before, after);
                if old && expected != P::default() { assert!(adopted.is_err(), "{name}"); }
                else { assert_eq!(adopted.unwrap(), P::default(), "{name}"); }
            }
        }
    }
}
#[test]
fn forwarded_producer_failure_and_unstarted_gbxml_remain_intact() {
    let (mut current, mut reserved) = (P::default(), P::default());
    let mut cx = StepContext { retained: &mut current, reserved: &mut reserved };
    let refusal = ValueError(P {copied_items:1, ..P::default()});
    let child = || Child { after:P::default(), reserved_after:P::default(), done:false, failure:Some(refusal) };
    let mut gbxml = GbxmlExportWork { original:child(), owners:Owners, closing:false };
    assert_eq!(gbxml.close_step(&mut cx).unwrap(), InteractiveJobCloseStep::Blocked);
    gbxml.closing = true;
    assert_eq!(gbxml.close_step(&mut cx), Err(refusal));
    let mut ifc = ModelExportWork { original_storeys:child() };
    assert_eq!(ifc.close_storeys(&mut cx), Err(refusal));
}
"""
(ticket / "🗑️generated/receipt-owner-proof.rs").write_text(prefix + check.replace("$cases", cases))
