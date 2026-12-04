from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile
import xml.dom.minidom as xml

ticket = Path(__file__).parent
backend = runpy.run_path(str(ticket / 'audit-xlsx-inverse-wrapper-live.py'))
prior = backend['prior']
stubs = backend['stubs'].replace(
    "pub struct ValueError;impl ValueError{pub fn invariant(_: &str)->Self{Self}pub fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}",
    "pub struct ValueError(RetainedCloneProgress);impl ValueError{pub fn invariant(_: &str)->Self{Self(Default::default())}pub fn with_retained_progress(self,p:RetainedCloneProgress)->Self{Self(p)}pub fn retained_progress(&self)->RetainedCloneProgress{self.0}}",
)
stubs = stubs.replace("#[derive(Clone,Copy,Default)]pub struct RetainedCloneProgress", "#[derive(Clone,Copy,Debug,Default)]pub struct RetainedCloneProgress")
stubs=stubs.replace('pub mod cell_address{pub struct XlsxCellVacancyAddress;}', 'pub mod cell_address{pub use crate::Address as XlsxCellVacancyAddress;}')
stubs=stubs.replace('pub successor:usize','pub successor:Option<usize>').replace('->Option<usize>{Some(self.successor)}','->Option<usize>{self.successor}')
stubs += r'''
extern crate self as semio_s_artifact_stdio_xlsx_base_retained_insert;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
    pub use crate::{diffs as diff, snapshots as snapshot};
} } } } }
pub use inverse_backing::{ScalarInverseBacking, close_scalar_inverse_parts, scalar_inverse_parts_close_demand};
use inverse_backing::ScalarInverseParts;
impl RetainedCloneStep { fn progress(&self) -> RetainedCloneProgress { match self { Self::Complete(p) | Self::Progress(p) => *p } } }
impl RetainedCloneProgress {
    fn saturating_add(self, right: Self) -> Self {
        Self { copied_items: self.copied_items.saturating_add(right.copied_items),
               copied_bytes: self.copied_bytes.saturating_add(right.copied_bytes),
               retained_capacity_bytes: self.retained_capacity_bytes.saturating_add(right.retained_capacity_bytes),
               released_bytes: self.released_bytes.saturating_add(right.released_bytes) }
    }
    fn checked_add(self, right: Self) -> Result<Self, ValueError> { Ok(self.saturating_add(right)) }
}

pub struct XlsxSnapshot { root: XmlNode }
pub struct XlsxDiff { inserted: XmlNode }
pub mod snapshots {
    pub use crate::XlsxSnapshot;
}
pub mod diffs {
    pub use crate::XlsxDiff;
}
pub struct Worksheet { part_path: String, namespace_uri: String }
pub struct Address { worksheet: Worksheet }
pub struct Draft { address: Address }
pub trait ScalarNumericMutationSource { fn scalar_numeric_fields(&self) -> Option<(&Address, &(), &())>; }
impl ScalarNumericMutationSource for Draft {
    fn scalar_numeric_fields(&self) -> Option<(&Address, &(), &())> { Some((&self.address, &(), &())) }
}
pub struct ScalarNumericInverseSources<'snapshot, 'mutation, 'diff> {
    pub root: RetainedCloneRef<'snapshot, XmlNode>,
    pub address: RetainedCloneRef<'mutation, Address>,
    pub inserted: RetainedCloneRef<'diff, XmlNode>,
    pub binding: ScalarAddressBinding,
    pub progress: RetainedCloneProgress,
}
pub struct ScalarNumericPreparation { proof: ScalarVacancyProof, compound: bool }
impl ScalarNumericPreparation {
    fn inverse_projection_quote() -> Result<(RetirementDemand, u64), ValueError> {
        Ok((RetirementDemand { copy_bytes: 120, depth: 1, ..Default::default() }, 21))
    }
    fn inverse_vacancy(&self) -> Result<&ScalarVacancyProof, ValueError> { Ok(&self.proof) }
    fn inverse_sources<'snapshot, 'mutation, 'diff, M: ScalarNumericMutationSource>(
        &self, mutn: RetainedCloneRef<'mutation,M>, snap: RetainedCloneRef<'snapshot,XlsxSnapshot>,
        diff: RetainedCloneRef<'diff,XlsxDiff>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<ScalarNumericInverseSources<'snapshot,'mutation,'diff>>> {
        let start = effect.performed_work();
        let result = if !effect.performed(21).unwrap() || (mutn.id, snap.id, diff.id) != (1, 2, 3) {
            Err(ValueError::invariant("wrong Store source"))
        } else {
            Ok(Some(ScalarNumericInverseSources {
                root: RetainedCloneRef { value: &snap.get().root, id: 2 },
                address: RetainedCloneRef { value: mutn.get().scalar_numeric_fields().unwrap().0, id: 1 },
                inserted: RetainedCloneRef { value: &diff.get().inserted, id: 3 },
                binding: ScalarAddressBinding { site: self.proof.site, successor: self.compound.then_some(0) },
                progress: RetainedCloneProgress { copied_bytes: 120, ..Default::default() },
            }))
        };
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }
}
'''
stubs = stubs.replace('mod xlsx_model{', 'mod xlsx_model{pub mod snapshot{pub use crate::snapshots::*;} pub mod diff{pub use crate::diffs::*;}')
source = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/↩️retained-inverse/drive.rs').resolve()
law = r'''
use inverse_drive::ScalarInverseDrive;
fn effect(demand: RetirementDemand, work: u64, marker: &mut Option<usize>) -> RetainedAllocationEffect<'_> {
    RetainedAllocationEffect {
        grant: Grant { maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes },
        marker, work,
    }
}
fn check(before: XmlNode, inserted: XmlNode, site: WorksheetChildInsertion, expected: &str, compound: bool) {
    let source = XlsxSnapshot { root: before };
    let patch = XlsxDiff { inserted };
    let part_path = "xl/表.xml";
    let namespace = "urn:sheet";
    let draft = Draft { address: Address { worksheet: Worksheet { part_path: part_path.into(), namespace_uri: namespace.into() } } };
    let original = RetainedCloneRef { value: &source, id: 2 };
    let mutation = RetainedCloneRef { value: &draft, id: 1 };
    let diff = RetainedCloneRef { value: &patch, id: 3 };
    let foreign = RetainedCloneRef { value: &patch, id: 9 };
    let keep_row = matches!(site, WorksheetChildInsertion::Cell { .. });
    let preparation = ScalarNumericPreparation { proof: ScalarVacancyProof { site: Site { insertion: site, keep_row } }, compound };
    let frame = scalar_inverse_frame_demand();
    let mut run = |cut: Option<usize>| {
        let mut drive = ScalarInverseDrive::<XlsxMutation>::default();
        let mut rows = None;
        let mut turns = 0;
        let mut retained = 0;
        while !drive.ready() && cut != Some(turns) {
            let (quote, work) = drive.demand(mutation, frame).unwrap();
            let mut denied = None;
            let turn = drive.advance(&preparation, mutation, original, diff, frame, &mut effect(Default::default(), work, &mut denied), |_,_,_,_| unreachable!());
            assert_eq!(turn.work, 0);
            assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Progress(_)));
            let mut marker = None;
            assert!(drive.advance(&preparation, mutation, original, foreign, frame, &mut effect(quote, work, &mut marker), |_,_,_,_| unreachable!()).result.is_err());
            let mut marker = None;
            let turn = drive.advance(&preparation, mutation, original, diff, frame, &mut effect(quote, work, &mut marker),
                |proof, src, staged, effect| frame_scalar_inverse(proof, src.root, src.inserted, staged, &mut rows, effect),
            );
            assert!(turn.work <= u128::from(work));
            let step = turn.result.unwrap();
            let observed = step.progress();
            assert!(observed.copied_bytes <= quote.copy_bytes);
            retained += observed.retained_capacity_bytes;
            turns += 1;
            assert!(turns < 5000, "stalled quote={}/{}/{}, work minted={work}, work used={}, receipt={observed:?}", quote.copy_bytes, quote.capacity_bytes, quote.release_bytes, turn.work);
        }
        let mut released = 0;
        for _ in 0..10 {
            if drive.terminal_is_empty() { break; }
            let quote = drive.close_demand().unwrap();
            let mut marker = None;
            let denied = drive.close(&mut effect(quote, 0, &mut marker)).unwrap();
            assert_eq!(denied.progress().released_bytes, 0);
            let mut marker = None;
            let mark = drive.close(&mut effect(quote, 1, &mut marker)).unwrap().progress();
            assert_eq!(mark.released_bytes, quote.release_bytes);
            released += mark.released_bytes;
        }
        assert!(drive.terminal_is_empty());
        if let Some(output) = rows.take() {
            assert!(cut.is_none());
            let [XlsxMutation::RemoveCell(value)] = output.as_slice() else { unreachable!() };
            assert_eq!(value.address.part_path, part_path);
            assert_eq!(value.address.namespace_uri, namespace);
            assert_eq!(value.address.local_name, "c");
            assert_eq!(value.address.node_path, [1,0,0]);
            assert_eq!(value.address.revision, expected);
            assert_eq!(value.keep_row, keep_row);
            let bytes = value.address.part_path.capacity() + value.address.namespace_uri.capacity() + value.address.local_name.capacity()
                + value.address.revision.capacity() + value.address.node_path.capacity() * std::mem::size_of::<usize>()
                + output.capacity() * std::mem::size_of::<XlsxMutation>();
            assert_eq!(retained, bytes + released);
        } else {
            assert!(cut.is_some());
            assert_eq!(retained, released);
        }
        turns
    };
    let turns = run(None);
    for cut in 0..turns {
        run(Some(cut));
    }
}
'''

tests = []
for before, added, after, site in prior['cases']:
    root, insertion, post = (xml.parseString(text).documentElement for text in (before, added, after))
    oracle = prior['revision'](post, [1, 0, 0])
    tests.append(f'check({backend["rust"](root)},{backend["rust"](insertion)},{site},"{oracle}",false);')
before=xml.parseString('<worksheet><!--head--><sheetData><row r="2"><c s="1" r="C2"/></row></sheetData></worksheet>').documentElement
inserted=xml.parseString('<c r="B2"><v>12.5</v></c>').documentElement
after=xml.parseString('<worksheet><!--head--><sheetData><row r="2"><c r="B2"><v>12.5</v></c><c s="1"/></row></sheetData></worksheet>').documentElement
site='WorksheetChildInsertion::Cell{sheet_data:1,row:0,cell:0}'
tests.append(f'check({backend["rust"](before)},{backend["rust"](inserted)},{site},"{prior["revision"](after,[1,0,0])}",true);')
with tempfile.TemporaryDirectory(dir=ticket / '🗑️generated') as temporary:
    directory = Path(temporary)
    code = directory / 'law.rs'
    includes = prior['prior']['support'] + prior['prior']['revision'] + backend['cursor'] + prior['prior']['includes']
    code.write_text(includes + 'use removal::*;use insertion::*;\n' + stubs + f'\n#[path = "{source}"] mod inverse_drive;\n' + law + 'fn main(){' + ''.join(tests) + '}')
    binary = directory / 'law'
    subprocess.run([shutil.which('rustc'), '--edition=2021', '-Awarnings', str(code), '-o', str(binary)], check=True, timeout=60)
    subprocess.run([str(binary)], check=True, timeout=30)
print('Numeric inverse drive matched independent XML, exact typed undo, and every prepublication cancellation cut')
