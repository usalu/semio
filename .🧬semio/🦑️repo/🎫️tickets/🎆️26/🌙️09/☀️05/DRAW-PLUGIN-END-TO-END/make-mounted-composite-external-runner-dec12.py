#!/usr/bin/env python3
"""🔬 Prepare the external-page witness against the exact mounted composite."""
from pathlib import Path

ticket = Path(__file__).parent
source = (ticket / "run-mounted-external-blob-effect-native-dec12.py").read_text()
source = source.replace('archive.name == "draw-raster-graph-reservation-dec12.zip"', 'archive.name == "draw-mounted-composite-test-dec12.zip"')
old = '    code += (ticket / "mounted-external-blob-effect-native-dec12.rs").read_text()'
new = '''    effect = (ticket / "mounted-external-blob-effect-native-dec12.rs").read_text()
    assert effect.count("renew_each_turn(65536, 1 << 30)") == 2
    effect = effect.replace("renew_each_turn(65536, 1 << 30)", "renew_each_turn(16384, 1 << 40)")
    assert effect.count("0..100_000") == 1
    code += effect.replace("0..100_000", "0..5_000")'''
assert source.count(old) == 1
source = source.replace(old, new)
old = '        if archive.name == "draw-artboard-root-cursor-dec12.zip":'
new = '''        if archive.name == "draw-mounted-composite-test-dec12.zip":
            for case in ("mounted_external_blob_effect_witness_cancel_pending", "mounted_reservation_cancel_retires_each_selected_frontier"):
                result = subprocess.run([str(dest), case, "--nocapture", "--test-threads=1"], check=True, timeout=120, text=True, capture_output=True, env={**os.environ, "RUST_MIN_STACK":"8388608", "CARGO_MANIFEST_DIR":str(manifest.parent)})
                print(result.stdout, flush=True)
                assert "1 passed; 0 failed" in result.stdout, (case, result.stdout, result.stderr)
'''
assert source.count(old) == 1
source = source.replace(old, new + old)
(ticket / "run-mounted-composite-external-dec12.py").write_text(source)
