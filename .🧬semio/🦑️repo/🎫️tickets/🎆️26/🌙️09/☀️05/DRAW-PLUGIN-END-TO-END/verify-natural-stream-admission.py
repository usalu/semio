"""🧪️ Compile the exact staged frame admission with isolated scheduler and stream doubles."""
from pathlib import Path
import json

generated = Path(__file__).parent / "🗑️generated"
sources = json.loads((generated / "svg-close-assembly.json").read_text())
host = next(item for item in sources if item["path"].endswith("natural-file-and-media-artifacts/🦀️.rs"))
fixture = next(item for item in sources if item["path"].endswith("streamed-decode/birth.json"))
candidate = (generated / host["generated"]).read_text()
law = json.loads((generated / fixture["generated"]).read_text())
start = candidate.index("pub fn admit_streamed_natural_decode")
end = candidate.index("/// 📄️ The ABI port", start)
extract = candidate[start:end]
cases = "\n".join(
    f'    trial({row["missingCapacity"]}, {row["missingCopy"]}, {row["factoryCalls"]}, {str(row["admitted"]).lower()});'
    for row in law["cases"]
)
support = r'''
#![allow(dead_code, private_interfaces)]
use semio_framework_job::StepContext;
use semio_framework_value::{ValueError, ValueRefusalKind};
mod semio_framework { #[derive(Clone, Copy)] pub struct ToolExecutionContract; }
mod semio_framework_value {
    #[derive(Debug, PartialEq, Eq)]
    pub enum ValueRefusalKind { InvalidValue, InvariantViolated, OwnershipLimit }
    #[derive(Debug, PartialEq, Eq)]
    pub struct ValueError(pub ValueRefusalKind);
    impl ValueError { pub fn literal(kind: ValueRefusalKind, _: &str) -> Self { Self(kind) } }
}
mod semio_framework_job {
    use super::*;
    pub type OriginalTurnFailure = ValueError;
    pub struct StepContext<'a> {
        pub grant: Grant,
        pub stock: Grant,
        pub progress: &'a mut RetainedCloneProgress,
    }
    impl StepContext<'_> {
        pub fn retained_grant(&self) -> Grant { self.grant }
        pub fn should_yield(&self) -> bool { false }
        pub fn is_cancelled(&self) -> bool { false }
        pub fn admit_supply(&self, demand: RetirementDemand) -> Result<(), ValueError> {
            if demand.copy_bytes > self.stock.maximum_copy_bytes || demand.capacity_bytes > self.stock.maximum_capacity_bytes || demand.depth > self.stock.maximum_depth {
                Err(ValueError(ValueRefusalKind::OwnershipLimit))
            } else {
                Ok(())
            }
        }
        pub fn consume_fuel(&mut self, work: u64) { assert_eq!(work, 1); }
        pub fn consume_retained(&mut self, progress: RetainedCloneProgress) -> Result<(), ValueError> {
            assert_eq!(progress.copied_items, 1);
            assert!(progress.copied_bytes <= self.grant.maximum_copy_bytes && progress.retained_capacity_bytes <= self.grant.maximum_capacity_bytes);
            *self.progress = progress;
            Ok(())
        }
    }
}
#[derive(Default)]
struct RetirementDemand { copy_bytes: usize, capacity_bytes: usize, depth: usize }
#[derive(Clone, Copy)]
struct Grant { maximum_items: usize, maximum_copy_bytes: usize, maximum_capacity_bytes: usize, maximum_depth: usize }
#[derive(Default, Debug, PartialEq, Eq)]
struct RetainedCloneProgress { copied_items: usize, copied_bytes: usize, retained_capacity_bytes: usize }

trait NaturalFileStream<T> {}
struct Parser([u8; 64]);
impl NaturalFileStream<usize> for Parser {}
struct NaturalFilePagedSource(Vec<u8>);
impl NaturalFilePagedSource { fn original(&self) -> Option<&[u8]> { Some(&self.0) } }
enum NaturalFileDecodeOwner<T> { Controlled(Box<StreamedNaturalDecodeCursor<T>>) }
struct StreamedNaturalDecodeCursor<T> {
    bytes: Option<Vec<u8>>,
    paged: Option<NaturalFilePagedSource>,
    stream: Box<dyn NaturalFileStream<T>>,
}
impl<T> StreamedNaturalDecodeCursor<T> {
    fn new(bytes: Option<Vec<u8>>, paged: Option<NaturalFilePagedSource>, length: usize, _: semio_framework::ToolExecutionContract, stream: Box<dyn NaturalFileStream<T>>) -> Self {
        assert_eq!(bytes.as_ref().map(Vec::len).or_else(|| paged.as_ref().map(|source| source.0.len())), Some(length));
        Self { bytes, paged, stream }
    }
}
'''
checks = r'''
const INPUT: usize = __INPUT__;
const FRAME: usize = size_of::<Parser>();
const CAPACITY: usize = FRAME + size_of::<StreamedNaturalDecodeCursor<usize>>();
const COPY: usize = CAPACITY + size_of::<NaturalFileDecodeOwner<usize>>();
const GRANT: Grant = Grant { maximum_items: 1, maximum_copy_bytes: COPY, maximum_capacity_bytes: CAPACITY, maximum_depth: 1 };

fn trial(missing_capacity: usize, missing_copy: usize, expected_calls: usize, expected_admission: bool) {
    for contiguous in [true, false] {
        let mut bytes = contiguous.then(|| vec![7; INPUT]);
        let mut paged = (!contiguous).then(|| NaturalFilePagedSource(vec![7; INPUT]));
        let mut progress = RetainedCloneProgress::default();
        let mut ctx = StepContext {
            progress: &mut progress, stock: GRANT,
            grant: Grant { maximum_capacity_bytes: CAPACITY - missing_capacity, maximum_copy_bytes: COPY - missing_copy, ..GRANT },
        };
        let mut calls = 0;
        let mut output = None;
        let admitted = admit_streamed_natural_decode(
            &mut bytes, &mut paged, semio_framework::ToolExecutionContract, FRAME,
            || { calls += 1; Box::new(Parser([0; 64])) }, &mut output, &mut ctx,
        ).unwrap();
        assert_eq!(calls, expected_calls);
        assert_eq!(admitted, expected_admission);
        assert_eq!(bytes.is_some() || paged.is_some(), !admitted);
        assert_eq!(output.is_some(), admitted);
        assert_eq!(progress.retained_capacity_bytes, if admitted { CAPACITY } else { 0 });
    }
}
#[test]
fn neutral_turn_cases() {
__CASES__
}
#[test]
fn finite_stock_refuses_before_factory_entry() {
    let mut bytes = Some(vec![7; INPUT]);
    let mut progress = Default::default();
    let mut ctx = StepContext {
        progress: &mut progress, grant: GRANT,
        stock: Grant { maximum_capacity_bytes: CAPACITY - 1, ..GRANT },
    };
    let mut output = None;
    let result = admit_streamed_natural_decode(
        &mut bytes, &mut None, semio_framework::ToolExecutionContract, FRAME,
        || -> Box<dyn NaturalFileStream<usize>> { panic!("factory called") }, &mut output, &mut ctx,
    );
    assert_eq!(result, Err(ValueError(ValueRefusalKind::OwnershipLimit)));
    assert!(bytes.is_some() && output.is_none());
}
#[test]
fn divergent_factory_cannot_take_original_input() {
    let mut bytes = Some(vec![7; INPUT]);
    let mut progress = Default::default();
    let mut ctx = StepContext { progress: &mut progress, grant: GRANT, stock: GRANT };
    let mut output = None;
    let result = admit_streamed_natural_decode(
        &mut bytes, &mut None, semio_framework::ToolExecutionContract, FRAME - 1,
        || Box::new(Parser([0; 64])), &mut output, &mut ctx,
    );
    assert_eq!(result, Err(ValueError(ValueRefusalKind::InvariantViolated)));
    assert!(bytes.is_some() && output.is_none());
    assert_eq!(progress, RetainedCloneProgress::default());
}
'''
(generated / "natural-stream-admission.rs").write_text(
    support + extract + checks.replace("__INPUT__", str(law["input"])).replace("__CASES__", cases)
)
