from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

plugin = Path('✏️s/🔌️plugins/🪺️nest')
fixture = json.loads(next(plugin.rglob('sheet-rebind-preview.json')).read_text())
job = next(
    path for path in plugin.rglob('🦀️.rs') if path.parent.name == '🏃️job' and '◻️2d' in str(path)
).read_text()
a = job.index('        if self.stock_rebind || self.session.has_pending_base() {', job.index('    pub fn view(&self)'))
view = job[a:job.index('        let metrics = self.session.metrics();', a)]
a = job.index('    fn publish(&mut self)')
publish = job[a:job.index('    fn refuse_large_layout', a)]
driver = r'''
#![allow(dead_code)]
use std::{collections::VecDeque, sync::Arc};
const TICK_OPERATION_BYTES: usize = 64;
#[derive(Clone, Copy)] struct ToolRunPayloadUpdate;
struct Nest2dSnapshot { placements: Vec<u8> }
#[derive(Default)] struct Nest2dRunView { source_revision: Option<[u8;32]>, phase: String, work_units: u64, best: Vec<u8> }
struct Session { base: Arc<Nest2dSnapshot>, pending: bool, work: u64 }
impl Session {
    fn has_pending_base(&self) -> bool { self.pending }
    fn preparation_progress(&self) -> Option<u64> { self.pending.then_some(self.work) }
    fn base(&self) -> &Arc<Nest2dSnapshot> { &self.base }
}
struct Identity { base_revision: [u8;32] }
struct Writer { progress: u64 }
impl Writer {
    fn identity(&self) -> Identity { Identity { base_revision: [4;32] } }
    fn retract_to(&mut self, _: u64) {}
    fn progress(&mut self, progress: u64) { self.progress = progress; }
}
enum JobPublicationKind { Fault }
struct Outbox;
impl Outbox { fn new(_: JobPublicationKind, _: Vec<u8>) -> Self { Self } }
mod protocol { pub enum ProtocolError { LimitExceeded(&'static str) } }
mod semio_framework_pack_json {
    pub fn to_json_string(view: &super::Nest2dRunView) -> String { view.phase.clone() }
}
fn layout_ops(_: &[u8]) -> Result<Vec<Vec<u8>>, protocol::ProtocolError> { Ok(vec![vec![3]]) }
fn chunk_run_payload(_: &mut u64, bytes: Vec<u8>) -> VecDeque<(ToolRunPayloadUpdate, Vec<u8>)> {
    VecDeque::from([(ToolRunPayloadUpdate, bytes)])
}
struct Job {
    stock_rebind: bool, session: Session, head: Arc<Nest2dSnapshot>, candidate: Vec<u8>, published: Vec<u8>,
    linear: Option<()>, linear_preparation: Option<()>, writer: Writer,
    operations: VecDeque<Vec<u8>>, chunks: VecDeque<(ToolRunPayloadUpdate, Vec<u8>)>,
    restate: bool, restating: bool, owed: bool, replacing: bool, publications: u64, outbox: Option<Outbox>,
}
impl Job {
    fn view(&self) -> Nest2dRunView {
        VIEW
        Nest2dRunView { best: self.candidate.clone(), ..Default::default() }
    }
    fn progress(&self, view: &Nest2dRunView) -> u64 { view.work_units }
    fn refuse_large_layout(&mut self, _: &Nest2dRunView) { panic!("unexpected refusal") }
    fn lend(&mut self, _: Option<(ToolRunPayloadUpdate, Vec<u8>)>) {}
    PUBLISH
}
fn main() {
    let args: Vec<usize> = std::env::args().skip(1).map(|arg| arg.parse().unwrap()).collect();
    let head = Arc::new(Nest2dSnapshot { placements: vec![1; args[1]] });
    let mut job = Job {
        stock_rebind: args[0] == 2, session: Session { base: Arc::clone(&head), pending: args[0] == 1, work: args[3] as u64 },
        head, candidate: vec![1; args[2]], linear: None, linear_preparation: None, writer: Writer { progress: 0 },
        operations: VecDeque::new(), chunks: VecDeque::new(), restate: true, restating: false, owed: false,
        replacing: false, publications: 0, outbox: None, published: Vec::new(),
    };
    let view = job.view();
    if args[0] != 0 {
        assert_eq!(view.phase, "preparing");
        assert_eq!(view.source_revision, Some([4;32]));
        assert!(view.best.is_empty());
    }
    job.publish();
    print!("{} {} {}", !job.operations.is_empty(), job.restate, job.writer.progress);
}
'''
generated = Path(__file__).parent / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch, sqlite3.connect(':memory:') as oracle:
    path = Path(scratch)
    check = path / 'test.rs'
    check.write_text(driver.replace('VIEW', view).replace('PUBLISH', publish))
    binary = path / 'test'
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', str(check), '-o', str(binary)], check=True)
    for row in fixture['publications']:
        expected = oracle.execute(
            'select not :pending and :candidate != :authored, :pending, case when :pending then :work else 0 end',
            row,
        ).fetchone()
        result = subprocess.check_output(
            [str(binary), str(int(row['pending'])), str(row['authored']), str(row['candidate']), str(row['work'])],
            text=True,
        ).split()
        actual = (result[0] == 'true', result[1] == 'true', int(result[2]))
        assert actual == expected == (row['layoutAccepted'], row['restating'], row['work']), row
    result = subprocess.check_output([str(binary), '2', '2', '3', '0'], text=True).split()
    assert result == ['false', 'true', '0']
print('Five replacement publication cases match the SQLite reference; pending revisions publish progress only')
