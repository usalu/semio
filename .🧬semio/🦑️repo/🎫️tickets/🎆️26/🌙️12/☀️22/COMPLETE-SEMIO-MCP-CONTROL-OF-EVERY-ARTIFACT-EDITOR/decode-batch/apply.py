"""🚜️ The archive phase `DecodeParent` takes decoder steps until the history is ready, a step gets nowhere, or the grant, the work, the
time slice, a yield or a cancellation says stop, and settles them as one receipt. `--check` verifies the anchors; `--root <tree>`
applies to another source tree."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
path = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs"
text = path.read_text()
if "fn history_decode_batch" in text:
    print("applied already")
    raise SystemExit

edits = [
    ("""struct StepTurn<'a,'b>{actual:std::sync::Mutex<&'a mut semio_framework_job::StepContext<'b>>,closing:bool}
""", """struct StepTurn<'a,'b>{actual:std::sync::Mutex<&'a mut semio_framework_job::StepContext<'b>>,closing:bool,spent:std::sync::atomic::AtomicU64}
"""),
    ("""        Ok(!paused&&(self.closing||!cx.is_cancelled())&&observed.checked_add(additional).is_some_and(|work|work<=cx.fuel_remaining()))""",
     """        Ok(!paused&&(self.closing||!cx.is_cancelled())&&observed.checked_add(additional).and_then(|work|work.checked_add(self.spent.load(std::sync::atomic::Ordering::Relaxed))).is_some_and(|work|work<=cx.fuel_remaining()))"""),
    ("""/// ⏱️ The shortest time one ladder call keeps taking hydration steps""", """/// 🧾️ The decoder steps of one ladder call: the last outcome, and the exact sums of what all of them spent.
struct HistoryDecodeBatch{turn:semio_framework_value::RetainedWorkOutcome<protocol::RetainedHistorySourceStep,semio_framework_value::OriginalRetirementFailure>,progress:RetainedCloneProgress,observed:u128,last_items:usize}

/// 🚜️ Takes history decoder steps until the history is ready, a step gets nowhere, the next step's quote or work no longer fits what is
/// left, the pass slice is spent, or the turn yields or is cancelled. Without a clock a call takes one step.
fn history_decode_batch(decoder:&mut protocol::RetainedHistoryDecode,work:&mut semio_framework_value_native_owned::native_decoding::OriginalWorkAuthority<semio_plugin_document_media::ArchiveWorkProducer>,source:&dyn protocol::RetainedWireByteSource,turn:&StepTurn<'_,'_>,grant:RetainedCloneGrant,log:&mut Option<protocol::HistoryLog>)->Result<HistoryDecodeBatch,semio_framework_value::ValueError>{
    use protocol::RetainedHistoryTurn as _;
    let clock=||turn.actual.try_lock().ok().map(|cx|(cx.now_us(),cx.fuel_remaining(),cx.deadline_us()));
    let started=clock();
    let slice=started.map_or(0,|(now,_,deadline)|semio_framework_trace::scaled_step_budget_us(HYDRATION_BATCH_SLICE_US,deadline.saturating_sub(now.unwrap_or_default())));
    let mut progress=RetainedCloneProgress::default();
    let(mut performed,mut observed)=(0u128,0u128);
    loop{
        let left=semio_plugin_reactor_app::remaining_plugin_turn_grant(grant,progress);
        let outcome=match work.with_loan(&mut (turn as &dyn semio_plugin_document_media::ArchiveWorkTurn),|loan|decoder.step(source,turn,left,log,loan)){Ok(outcome)=>outcome,Err(error)=>semio_framework_value::RetainedWorkOutcome{work:0,result:Err(semio_framework_value::OriginalRetirementFailure::from_work_refusal(error))}};
        let step=decoder.take_receipt().map_or_else(||match &outcome.result{Err(error)=>error.retained_progress(),_=>Default::default()},|(_,progress)|progress);
        progress=progress.checked_add(step)?;
        observed=observed.saturating_add(decoder.last_turn_native_work());
        performed=performed.saturating_add(outcome.work);
        let spent=u64::try_from(performed.max(observed)).unwrap_or(u64::MAX);
        turn.spent.store(spent,std::sync::atomic::Ordering::Relaxed);
        let advanced=matches!(outcome.result,Ok(protocol::RetainedHistorySourceStep::Progress))&&(step!=RetainedCloneProgress::default()||outcome.work!=0);
        let next=semio_plugin_reactor_app::remaining_plugin_turn_grant(grant,progress);
        let open=advanced&&!turn.should_yield()&&!turn.is_cancelled()&&hydration_batch_open(false,next.maximum_items,started.zip(clock()).and_then(|(start,now)|now.0.zip(start.0)).map(|(now,start)|now.saturating_sub(start)),slice)
            &&clock().is_some_and(|(_,fuel,_)|fuel.saturating_sub(spent)>=protocol::RetainedHistorySourceDecode::work_demand(next))
            &&decoder.demands(next.maximum_copy_bytes).is_ok_and(|demand|demand.copy_bytes<=next.maximum_copy_bytes&&demand.capacity_bytes<=next.maximum_capacity_bytes&&demand.release_bytes<=next.maximum_release_bytes&&demand.depth<=next.maximum_depth);
        if !open{
            return Ok(HistoryDecodeBatch{turn:semio_framework_value::RetainedWorkOutcome{work:performed,result:outcome.result},progress,observed,last_items:step.copied_items});
        }
    }
}

/// ⏱️ The shortest time one ladder call keeps taking hydration steps"""),
]
for old, new in edits:
    assert text.count(old) == 1, (old[:70], text.count(old))
    text = text.replace(old, new)

for closing in ("true", "false"):
    construction = "let actual=StepTurn{actual:std::sync::Mutex::new(&mut *cx),closing:" + closing + "};"
    assert text.count(construction) == 1, ("StepTurn construction", closing, text.count(construction))
    text = text.replace(construction, construction[:-2] + ",spent:Default::default()};")

start = text.index("                let turn=match active.work.with_loan(&mut (&actual as &dyn semio_plugin_document_media::ArchiveWorkTurn),|loan|decoder.step(")
end = text.index("                let step=receive_archive(cx,grant,fuel,turn,progress,observed)?;\n", start)
text = text[:start] + """                let HistoryDecodeBatch{turn,progress,observed,last_items}=history_decode_batch(decoder,&mut active.work,source,&actual,grant,&mut active.decoded_history)?;
                drop(actual);
""" + text[end:]
old = """                let step=receive_archive(cx,grant,fuel,turn,progress,observed)?;
                match step {
"""
new = """                let step=receive_archive(cx,grant,fuel,turn,progress,observed)?;
                if !active.merge && !matches!(step, protocol::RetainedHistorySourceStep::Progress | protocol::RetainedHistorySourceStep::Blocked) {
                    let batched = progress.copied_items.saturating_sub(last_items) as u64;
                    active.decoded = active.decoded.saturating_add(batched);
                    active.completed = active.completed.saturating_add(batched);
                    active.total = active.total.saturating_add(batched);
                }
                match step {
"""
assert text.count(old) == 1, ("receive", text.count(old))
text = text.replace(old, new)
here = pathlib.Path(__file__).parent
text = text.rstrip("\n") + "\n" + (here / "law.rs").read_text()
fixtures = path.parent / "🧪️tests/🧫️fixtures"
text = text.replace("protocol::RetainedHistorySourceDecode::work_demand(next)", "protocol::RetainedHistoryDecode::work_demand(next)")
history = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🦀️.rs"
library = history.read_text()
anchor = "    /// 🩺️ One bounded line naming the decoder's frontier"
assert library.count(anchor) == 1, ("history", library.count(anchor))
library = library.replace(anchor, """    /// 🧮️ The most work one decoder step may perform under `grant`.
    pub fn work_demand(grant: RetainedCloneGrant) -> u64 { RetainedHistorySourceDecode::work_demand(grant) }

""" + anchor)
if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
path.write_text(text)
history.write_text(library)
fixtures.mkdir(parents=True, exist_ok=True)
(fixtures / "history-decode-batch.json").write_text((here / "history-decode-batch.json").read_text())
print("applied")
