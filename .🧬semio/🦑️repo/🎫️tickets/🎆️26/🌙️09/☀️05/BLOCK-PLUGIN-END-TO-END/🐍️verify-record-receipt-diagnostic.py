"""🔎 Observe the actual generic Pack receipt overlap in a scoped test binary."""
import os
from pathlib import Path
if "root" not in globals():
    ticket = Path(__file__).parent
    runner = (ticket / "🐍️verify-context-native-progress.py").read_text().replace('"🐍️verify-brep-source-test.py"', '"🐍️verify-record-receipt-diagnostic.py"')
    os.environ["SEMIO_BREP_EXPLAIN_FAILURE"] = "1"
    os.sys.argv = [str(ticket / "🐍️verify-context-native-progress.py"), "--brep-source"]
    exec(compile(runner, str(ticket / "🐍️verify-context-native-progress.py"), "exec"))
else:
    text = (ticket / "🐍️verify-brep-source-test.py").read_text()
    text = text.replace('codec_text = codec.read_text()', '''codec_text = codec.read_text()
codec_text = codec_text.replace('let before=native.construction_submitted()?;', 'let before=native.construction_submitted()?;let owned_before=native.owned_bytes();')
codec_text = codec_text.replace('let accepted=record_progress_delta(native.construction_submitted()?,before)?;', 'let accepted=record_progress_delta(native.construction_submitted()?,before)?;if actual.is_some(){eprintln!("PACK_OWNED before={owned_before} after={} actual={actual:?} accepted={accepted:?} reported={:?}",native.owned_bytes(),turn.result.as_ref().map_or_else(|e|e.retained_progress(),|p|*p));}')''')
    text = text.replace('    test_copy.write_text(test_text)', '''    test_text = test_text.replace('assert!(receiver.terminal_is_empty());', 'eprintln!("CLOSE case={case:?} demand={:?} receipt={:?} remaining={:?}",receiver.close_demand(offered.maximum_copy_bytes),caller.cumulative_receipt(),caller.remaining_grant()); caller.turn_with_decoder(offered,&mut decoder,|cx|{eprintln!("CLOSE_AXES {}",cx.retained_axes_text());Ok(())}).unwrap(); assert!(receiver.terminal_is_empty());')
    test_copy.write_text(test_text)''')
    exec(compile(text, str(ticket / "🐍️verify-brep-source-test.py"), "exec"))
