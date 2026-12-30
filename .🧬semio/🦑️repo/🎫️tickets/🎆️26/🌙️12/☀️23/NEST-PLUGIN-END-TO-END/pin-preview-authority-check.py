from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).parent
fixture = json.loads((ticket / 'pin-preview-authority.json').read_text())
plugin = Path('✏️s/🔌️plugins/🪺️nest')
source = next(
    path for path in plugin.rglob('🦀️.rs') if path.parent.name == '🧾️command-enum' and '◻️2d' in str(path)
).read_text()
pin_scope = source[source.index('fn adopts_solver_pin('):source.index('fn reads_solver_preview(')]
snapshot = source[source.index('        let adopts_pin ='):source.index('        let original: Result<_, Fault>')]
start = source.index('            let has_active_payload =', source.index(snapshot))
preview = source[start:source.index('            let preview =', start)]
program = r'''
#![allow(dead_code)]
enum Nest2dEditorCommand { Pin { keys: () }, PinAll, Unpin, CanvasPointerUp { cancelled: bool } }
PIN_SCOPE
fn reads_solver_preview(command: &Nest2dEditorCommand) -> bool { !matches!(command, Nest2dEditorCommand::Unpin) }
fn has_frozen_drag(_: &Nest2dEditorCommand, _: ()) -> bool { false }
enum ArtifactCommandWorkStep { Pending { stage: &'static str, preview: &'static [u8] }, Reduce }
struct Context { eligible: bool, charged: usize }
impl Context {
    fn is_cancelled(&self) -> bool { !self.eligible }
    fn should_yield(&self) -> bool { false }
    fn fuel_remaining(&self) -> usize { usize::from(self.eligible) }
    fn consume_fuel(&mut self, work: usize) { self.charged += work; }
}
struct SnapshotRead(bool);
impl SnapshotRead {
    fn validate_current(&self, _: &(), cx: &Context) -> Result<(), &'static str> {
        assert_eq!(cx.charged, 1);
        if self.0 { Ok(()) } else { Err("authority") }
    }
}
struct Operation { canonical_base_revision: [u8; 32] }
struct Inputs<'a> { command: &'a Nest2dEditorCommand, snapshot_read: SnapshotRead, snapshot: &'static (), operation: Operation }
struct Run { payload: Option<()>, accepted: bool }
struct View { locale: () }
mod tools { pub mod pin { pub const TOOL_ID: &str = "pin"; } pub mod nest {
    pub fn run_view_for_revision(run: Option<super::super::Run>, _: Option<[u8; 32]>) -> Option<()> {
        run.filter(|run| run.accepted).map(|_| ())
    }
} }
mod semio_plugin { pub fn surface_name(_: (), english: &'static str, _: &'static str) -> &'static str { english } }
fn refusal(code: &str, _: &str) -> &'static str { assert_eq!(code, "nest2d.pin.preview-stale"); "preview" }
fn work(input: &Inputs<'_>, cx: &mut Context, active: bool, original_run: Option<Run>, active_tool: &str) -> Result<ArtifactCommandWorkStep, &'static str> {
    SNAPSHOT
    let transient = ();
    let nest_run = active.then_some(());
    let view: Option<View> = None;
    PREVIEW
    Ok(ArtifactCommandWorkStep::Reduce)
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let command = match args[0].as_str() {
        "pin" => Nest2dEditorCommand::Pin { keys: () }, "pin-all" => Nest2dEditorCommand::PinAll,
        "pointer-up" => Nest2dEditorCommand::CanvasPointerUp { cancelled: false },
        "pointer-cancel" => Nest2dEditorCommand::CanvasPointerUp { cancelled: true },
        _ => Nest2dEditorCommand::Unpin,
    };
    let flag = |index: usize| args[index] == "1";
    let input = Inputs { command: &command, snapshot_read: SnapshotRead(flag(2)), snapshot: &(), operation: Operation { canonical_base_revision: [7;32] } };
    let mut context = Context { eligible: flag(1), charged: 0 };
    let run = Some(Run { payload: flag(4).then_some(()), accepted: flag(5) });
    print!("{}", match work(&input, &mut context, flag(3), run, &args[6]) {
        Ok(ArtifactCommandWorkStep::Pending { stage, .. }) => { assert_eq!(stage, "pin-source"); "pending" }
        Ok(ArtifactCommandWorkStep::Reduce) => "reduce",
        Err(reason) => reason,
    });
}
'''
generated = ticket / '🗑️generated'
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as directory, sqlite3.connect(':memory:') as oracle:
    path = Path(directory)
    source_path = path / 'check.rs'
    source_path.write_text(program.replace('PIN_SCOPE', pin_scope).replace('SNAPSHOT', snapshot).replace('PREVIEW', preview))
    binary = path / 'check'
    subprocess.run(['rustup', 'run', 'stable', 'rustc', '--edition', '2021', str(source_path), '-o', str(binary)], check=True)
    for row in fixture:
        row.setdefault('tool', 'transform')
        expected = oracle.execute('''
            select case
                when :command not in ('pin','pin-all') and not (:command = 'pointer-up' and :tool = 'pin') then 'reduce'
                when not :eligible then 'pending'
                when not :current then 'authority'
                when :active and :payload and not :decoded then 'preview'
                else 'reduce' end
        ''', row).fetchone()[0]
        tested = subprocess.check_output(
            [str(binary), *(str(row[key]) for key in ('command', 'eligible', 'current', 'active', 'payload', 'decoded', 'tool'))],
            text=True,
        )
        assert tested == row['result'] == expected, row
print(f'{len(fixture)} retained pin gate cases agree with the SQLite reference')
