"""⏱️ A command turn goes on while the command's own job is runnable, bounded by time, fuel, cancel and a stall limit:
apply.py --root <tree> [--check]."""
import json,pathlib,sys
check='--check' in sys.argv
root=pathlib.Path(sys.argv[sys.argv.index('--root')+1])
plugin=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'
live=pathlib.Path(__file__).resolve().parents[8]/'.cache/native-mcp/live-next'
edits={}
def read(path): return edits[path] if path in edits else path.read_text()
def replace(path,old,new,count=1):
    text=read(path); assert text.count(old)==count,f'{path}: {text.count(old)} x {old[:80]!r}'; edits[path]=text.replace(old,new)

job=plugin/'👷️job/🦀️.rs'
replace(job,'#[doc(hidden)]\npub fn preview_resume_after_ack(','''/// ⏳️ Executing microseconds one turn keeps running a command's own job: a person's action still gets in between turns.
pub const COMMAND_TURN_SLICE_US: u64 = 120_000;
/// 🧱️ The most command stages one turn drives, whatever its clock reads.
pub const COMMAND_UNITS_PER_TURN: usize = 4_096;
/// 🪫️ Consecutive stages without paid progress or work after which a command is taken to wait for someone else: a stage
/// that only changes state posts neither, a blocked command posts neither for ever.
pub const COMMAND_STALL_UNITS: usize = 8;

/// 🚦️ Whether the command frame drives its next stage in this turn.
pub fn command_unit_open(unit: usize, stalled: usize, elapsed_us: Option<u64>, cancelled: bool, yielding: bool, items: usize) -> bool {
    unit < COMMAND_UNITS_PER_TURN && stalled < COMMAND_STALL_UNITS && !cancelled && !yielding && items > 0 && elapsed_us.is_some_and(|elapsed| elapsed < COMMAND_TURN_SLICE_US)
}

#[doc(hidden)]
pub fn preview_resume_after_ack(''')

app=plugin/'🧵️instance/🔌️plugin-app-impl/🦀️.rs'
replace(app,'const COMMAND_UNITS_PER_TURN:usize=128;\n','')
replace(app,'        for unit in 0..COMMAND_UNITS_PER_TURN{\n            let(progress,work)=','''        let started=cx.now_us();
        let mut stalled=0;
        for unit in 0..semio_plugin_job::COMMAND_UNITS_PER_TURN{
            let(progress,work)=''',2)
replace(app,'            if cx.is_cancelled()||cx.should_yield()||(cx.retained_progress()==progress&&cx.original_work_units_spent()==work){break}\n','''            stalled=if cx.retained_progress()==progress&&cx.original_work_units_spent()==work{stalled+1}else{0};
            let elapsed=started.zip(cx.now_us()).map(|(start,now)|now.saturating_sub(start));
            if !semio_plugin_job::command_unit_open(unit+1,stalled,elapsed,cx.is_cancelled(),cx.should_yield(),cx.retained_grant().maximum_items){break}
''',2)

tests=plugin/'🧪️tests/🤖️agent-lane-preview/🦀️.rs'
replace(tests,'    #[test]\n    fn acknowledged_preview_resumes_only_with_funding_and_without_yield_or_cancel() {','''    /// ⚖️ LAW: a command turn goes on while its job can move, and ends at the slice, the fuel, a cancel or a command that waits.
    #[test]
    fn command_unit_gate_matches_the_language_agnostic_fixture() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/command-unit-gate.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let number = |name: &str| row[name].as_u64().unwrap() as usize;
            let flag = |name: &str| row[name].as_bool().unwrap();
            assert_eq!(semio_plugin_job::command_unit_open(number("unit"), number("stalled"), row["elapsedUs"].as_u64(), flag("cancelled"), flag("yielding"), number("items")), flag("open"), "{}", row["id"]);
        }
    }

    #[test]
    fn acknowledged_preview_resumes_only_with_funding_and_without_yield_or_cancel() {''')

def gate(name,open_,unit=1,stalled=0,elapsed=1000,cancelled=False,yielding=False,items=1):
    return {'id':name,'unit':unit,'stalled':stalled,'elapsedUs':elapsed,'cancelled':cancelled,'yielding':yielding,'items':items,'open':open_}
rows=[gate('runnable job',True),gate('state-only stages',True,stalled=7),gate('waiting command',False,stalled=8),gate('slice used up',False,elapsed=120000),
      gate('slice still open',True,elapsed=119999),gate('no clock',False,elapsed=None),gate('cancelled',False,cancelled=True),gate('fuel used up',False,yielding=True),
      gate('no items left',False,items=0),gate('unit limit',False,unit=4096)]
edits[plugin/'🧪️tests/🧫️fixtures/command-unit-gate.json']=json.dumps(rows,separators=(',',':'))+'\n'

name='🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-7/🧭️ribbon-menus-and-surface-context/🦀️.rs'
law=plugin/name
source=(live/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'/name).read_text()
start=source.index('    /// 🔢️ LAW: under the per-turn loop of the command frame'); end=source.index('    /// 🪜️ LAW: a pending preview keeps its turns',start)
block=source[start:end]
def inside(old,new):
    global block
    assert block.count(old)==1,old; block=block.replace(old,new)
inside('            for unit in 0..128 {\n','''            let (started, mut stalls) = (cx.now_us(), 0);
            for unit in 0..semio_plugin_job::COMMAND_UNITS_PER_TURN {
''')
a=block.index('                let stalled = cx.retained_progress()'); b=block.index('            }\n        }\n        assert!(settled',a)
block=block[:a]+'''                stalls = if cx.retained_progress() == progress && cx.original_work_units_spent() == work { stalls + 1 } else { 0 };
                let elapsed = started.zip(cx.now_us()).map(|(start, now)| now.saturating_sub(start));
                if !semio_plugin_job::command_unit_open(unit + 1, stalls, elapsed, cx.is_cancelled(), cx.should_yield(), cx.retained_grant().maximum_items) {
                    *ends.entry(format!("unit={unit} stalls={stalls} yield={} elapsed={elapsed:?} gates={}", cx.should_yield(), semio_framework_job::StepLedger::silent_gate_ring().join(">"))).or_default() += 1;
                    break;
                }
'''+block[b:]
text=read(law); anchor='    /// 🪜️ LAW: a pending preview keeps its turns'; old=text.find('    /// 🔢️ LAW: under the per-turn loop of the command frame')
if old>=0:
    stop=text.index(anchor,old); edits[law]=text[:old]+block+text[stop:]
elif anchor in text: replace(law,anchor,block+anchor)
else:
    assert text.rstrip().endswith('}'); cut=text.rstrip().rindex('}'); edits[law]=text[:cut].rstrip(' ')+'\n'+block.rstrip()+'\n'+text[cut:]

for path,text in edits.items():
    print(('would write ' if check else 'write ')+str(path.relative_to(root)))
    if not check: path.write_text(text)
