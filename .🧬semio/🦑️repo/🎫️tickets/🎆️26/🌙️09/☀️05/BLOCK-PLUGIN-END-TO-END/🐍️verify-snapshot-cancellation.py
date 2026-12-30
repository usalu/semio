"""🧪 Run the live Store cancellation tests with the existing pinned Context graph."""
import json
import os
from pathlib import Path
import runpy
import subprocess

if "root" not in globals():
    ticket = Path(__file__).parent
    runner = (ticket / "🐍️verify-context-native-progress.py").read_text()
    runner = runner.replace('"🐍️verify-brep-source-test.py"', '"🐍️verify-snapshot-cancellation.py"')
    os.sys.argv = [str(ticket / "🐍️verify-context-native-progress.py"), "--brep-source"]
    exec(compile(runner, str(ticket / "🐍️verify-context-native-progress.py"), "exec"))
else:
    base = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/🫴️receiving"
    source_text = (base / "🦀️.rs").read_text()
    source_text = source_text[:source_text.index("/// ✅️ Holds the completed snapshot")]
    tests = (base / "🧪️tests/🦀️.rs").read_text()
    declaration = tests[tests.index("#[derive(Debug,PartialEq"):tests.index("impl OriginalArtifactPackReceiving")]
    helpers = tests[tests.index("fn stock()->"):tests.index("fn step_once<")]
    helpers += tests[tests.index("fn step_once<"):tests.index("#[test]\nfn original_snapshot_pack_receives_paged_source")]
    helpers += tests[tests.index("fn close_once("):tests.index("#[test]\nfn original_snapshot_pack_receiving_preserves_same_source_control")]
    selected = tests[tests.index("#[derive(semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]\nstruct PendingRecord"):]
    selected = selected.replace('include_str!("🔣️cancel-batch.json")', f'include_str!({json.dumps(str(base / "🧪️tests/🔣️cancel-batch.json"), ensure_ascii=False)})')
    actual_record = tests[tests.index("#[test]\nfn original_owned_record_receiving_moves_text_backing"):tests.index("#[derive(semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]\nstruct PendingRecord")]
    test_body = "use super::*;\n" + declaration + helpers + actual_record + selected
    module = out / "snapshot-tests.rs"
    module.write_text(source_text + "\n#[cfg(test)] mod tests {\n" + test_body + "\n}\n")
    harness = out / "snapshot-test-main.rs"
    harness.write_text('#![allow(dead_code)]\nuse semio_framework_value_testing_allocator as _;\n#[path="snapshot-tests.rs"] mod snapshot;\nmod original_close {\n use semio_framework_value::{AuthoringWallet,RetainedAllocationEffect,RetainedCloneGrant};\n pub fn funded_invoked<R>(grant:RetainedCloneGrant,operation:impl FnOnce(&mut RetainedAllocationEffect<\'_>)->R)->R{AuthoringWallet::new(grant,1<<24).run_invoked(grant,1<<12,operation).expect("authoring effect").expect("work quote admitted").output}\n}\n')
    close_source = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🪙️close/🦀️.rs").read_text()
    stock_source = close_source[close_source.index("pub(crate) struct ConstructionStock"):close_source.index("/// 🧊️ A copyable cell")]
    stock_source += close_source[close_source.index("pub(crate) fn retire<T:"):close_source.index("/// ♻️ One funded original close turn")]
    harness.write_text(harness.read_text().replace("\n}\n", "\n" + stock_source + "\n}\n", 1))
    # Selected tests use the same funded-invocation helper directly.
    text = module.read_text().replace("use super::*;\n", "use super::*;\nuse crate::original_close::{funded_invoked,retire};\n", 1)
    module.write_text(text)
    editor = build / "semio-s-artifact-block-3d-editor/02a8f9b84b76be8b/fingerprint/test-lib-semio_s_artifact_block_3d_editor.json"
    registry = build / "semio-os-store-codec-registry/3175a64bb5eeb033/fingerprint/lib-semio_os_store_codec_registry.json"
    identities = {row[1]: row[3] for row in json.loads(editor.read_text())["deps"]}
    identities.update({row[1]: row[3] for row in json.loads(registry.read_text())["deps"]})
    command = ["rustc", "--edition=2021", "--test", "--crate-name", "snapshot_cancellation", str(harness), "-L", f"dependency={deps}", "-L", f"dependency={out}"]
    for alias in ["semio_framework_value", "semio_framework_value_native_owned", "semio_framework_value_native_decoding_loan", "semio_framework_dsl_record", "semio_framework_dsl_record_derive", "semio_os_pack", "semio_os_semio", "pack", "protocol", "serde", "serde_json", "semio_framework_trace_memory_testing", "semio_framework_value_testing_allocator"]:
        fp = by_alias.get(alias)
        if fp is None and alias == "semio_framework_trace_memory_testing":
            fp = build / "semio-framework-trace-memory-testing/45a375f6f40e18c1/fingerprint/lib-semio_framework_trace_memory_testing.json"
        if fp is None and alias == "semio_framework_value_testing_allocator":
            fp = build / "semio-framework-value-testing-allocator/dc30adcd81f8eed5/fingerprint/lib-semio_framework_value_testing_allocator.json"
        if fp is None:
            fp = index[identities[alias]]
        artifact = rebuilt.get(fp) or cached(fp)
        command += ["--extern", f"{alias}={artifact}"]
        if fp not in rebuilt and artifact.with_suffix(".rmeta").is_file():
            command += ["--extern", f"{alias}={artifact.with_suffix('.rmeta')}"]
    binary = out / "snapshot-cancellation-tests"
    subprocess.run([*command, "-o", str(binary)], check=True)
    subprocess.run([str(binary), "--nocapture"], check=True)
