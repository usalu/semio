"""🔬 Compare copied BRep quote ceilings under the authored finite stock."""
import os
from pathlib import Path
if "root" not in globals():
    ticket=Path(__file__).parent
    runner=(ticket/"🐍️verify-context-native-progress.py").read_text().replace('"🐍️verify-brep-source-test.py"','"🐍️verify-binding-ceiling.py"')
    os.environ["SEMIO_BREP_EXPLAIN_FAILURE"]="1"
    os.environ["SEMIO_BREP_TURN_TRACE"]="1"
    os.sys.argv=[str(ticket/"🐍️verify-context-native-progress.py"),"--brep-source"]
    exec(compile(runner,str(ticket/"🐍️verify-context-native-progress.py"),"exec"))
else:
    script=(ticket/"🐍️verify-brep-source-test.py").read_text()
    script=script.replace('original = (base / "🧬️schema/📸️snapshot/📥️original/🦀️.rs").read_text()', '''original = (base / "🧬️schema/📸️snapshot/📥️original/🦀️.rs").read_text()
needle="let (item_limit, work_limit) = OriginalSnapshotRecordReceiving::<SemioBrepSnapshot>::record_batch_limits();"
assert original.count(needle)==2
original=original.replace(needle,needle+' let item_limit = if self.receiver.assembling_record() { item_limit } else { std::env::var("SEMIO_ITEMS").unwrap().parse::<usize>().unwrap() };')
original=original.replace('grant.maximum_copy_bytes.min(65_536)', 'grant.maximum_copy_bytes.min(if !self.receiver.assembling_record() {std::env::var("SEMIO_BYTES").unwrap().parse::<usize>().unwrap()} else {65_536})')
original=original.replace('.min(65_536).max(demand.copy_bytes)', '.min(if !self.receiver.assembling_record() {std::env::var("SEMIO_BYTES").unwrap().parse::<usize>().unwrap()} else {65_536}).max(demand.copy_bytes)')
original=original.replace('maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes:', 'maximum_capacity_bytes: if !self.receiver.assembling_record() && std::env::var_os("SEMIO_WIDE_COPY").is_some() { grant.maximum_capacity_bytes.min(std::env::var("SEMIO_BYTES").unwrap().parse::<usize>().unwrap()).max(demand.capacity_bytes) } else { demand.capacity_bytes }, maximum_release_bytes:')''')
    script=script.replace('    test_copy.write_text(test_text)', '''    test_text=test_text.replace('caller.turn_with_decoder(offered, &mut decoder, |cx| {\\n                cx.with_original_retirement(|cx| receiver.close_step(cx).map(|_| ()))\\n            })','caller.retirement_turn_with_decoder(offered, &mut decoder, |cx| receiver.close_step(cx).map(|_| ()))')
    test_text=test_text.replace('caller.turn_with_decoder(offered, &mut decoder, |cx| cx.with_original_retirement(|cx| {','caller.retirement_turn_with_decoder(offered, &mut decoder, |cx| {').replace('            })).unwrap();','            }).unwrap();')
    test_text=test_text.replace('assert!(receiver.terminal_is_empty());','eprintln!("CLOSE_FINAL fuel={} receipt={:?} remaining={:?}",caller.fuel_remaining(),caller.cumulative_receipt(),caller.remaining_grant());assert!(receiver.terminal_is_empty());')
    test_text=test_text.replace('        caller.turn_with_decoder(offered, &mut decoder, |cx| {\\n            cx.with_original_work_loan', '        let timed=std::time::Instant::now();caller.turn_with_decoder(offered, &mut decoder, |cx| {\\n            cx.with_original_work_loan')
    test_text=test_text.replace('if [10,100,1000,10000,65535].contains(&step)', 'eprintln!("TURN_US {}",timed.elapsed().as_micros()); if [10,100,1000,10000,65535].contains(&step)')
    test_text=test_text.replace('let result = receiver.advance(&original, cx); if step < 160', 'let timed=std::time::Instant::now();let result = receiver.advance(&original, cx);eprintln!("ADVANCE_US {}",timed.elapsed().as_micros()); if step < 160')
    test_text=test_text.replace('    assert!(caller.turn_with_decoder(offered, &mut decoder, |cx| receiver.advance(&relocated, cx)).is_err());','    let before=caller.cumulative_receipt(); assert!(caller.turn_with_decoder(offered, &mut decoder, |cx| receiver.advance(&relocated, cx)).is_err()); eprintln!("CHECK_RELOCATED before={before:?} after={:?}",caller.cumulative_receipt());')
    test_text=test_text.replace('        assert!(!caller.turn_with_decoder(denied, &mut decoder, |cx| receiver.take(&mut output, cx)).unwrap());','        let before=caller.cumulative_receipt(); assert!(!caller.turn_with_decoder(denied, &mut decoder, |cx| receiver.take(&mut output, cx)).unwrap()); eprintln!("CHECK_DENIED before={before:?} after={:?}",caller.cumulative_receipt());')
    test_text=test_text.replace('        assert!(caller.turn_with_decoder(offered, &mut decoder, |cx| receiver.take(&mut duplicate_output, cx)).is_err());','        let before=caller.cumulative_receipt(); assert!(caller.turn_with_decoder(offered, &mut decoder, |cx| receiver.take(&mut duplicate_output, cx)).is_err()); eprintln!("CHECK_DUPLICATE before={before:?} after={:?}",caller.cumulative_receipt());')
    test_copy.write_text(test_text)''')
    script=script.replace('subprocess.run([str(out / "prepared-brep"), "--nocapture"], check=True)', '''
failures=[]
for items,copy,wide in ((2048,393216,True),):
    env={**os.environ};env.pop("SEMIO_WIDE_COPY",None)
    env["SEMIO_ITEMS"]=str(items);env["SEMIO_BYTES"]=str(copy)
    if wide: env["SEMIO_WIDE_COPY"]="1"
    print(f"CEILING {items} copy={copy} wide={wide}",flush=True)
    result=subprocess.run([str(out / "prepared-brep"),"--nocapture"],env=env)
    print(f"CEILING_RESULT {items} copy={copy} wide={wide} exit={result.returncode}",flush=True)
    if result.returncode: failures.append(result.returncode)
if failures: raise SystemExit(failures[0])
''')
    exec(compile(script,str(ticket/"🐍️verify-brep-source-test.py"),"exec"))
