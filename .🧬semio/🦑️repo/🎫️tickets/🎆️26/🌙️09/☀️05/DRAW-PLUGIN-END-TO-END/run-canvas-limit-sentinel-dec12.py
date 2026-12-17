#!/usr/bin/env python3
"""🧪 Link and run the prepared R2 segment-access sentinel."""
import subprocess
from pathlib import Path

ticket = Path(__file__).parent.resolve()
out = ticket / "🗑️generated/cbtest-window_transient"
response = out / "canvas-limit-sentinel.rsp"
base = Path.cwd() / ".cache/b/r/m/u/l/p43afb/debug/build"
macro, = (base / "semio-framework-async-macros").glob("*/out/libsemio_framework_async_macros-*.dylib")
trace, = (base / "semio-framework-trace").glob("*/out/libsemio_framework_trace-*.rlib")
subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "@" + str(response), "--extern", f"semio_framework_async_macros={macro}", "--extern", f"semio_framework_trace={trace.with_suffix('.rmeta')}", "--extern", f"semio_framework_trace={trace}"], check=True, timeout=180)
result = subprocess.run([str(out / "canvas-limit-sentinel"), "excess_first_lane_is_refused_before_any_segment_access", "--nocapture", "--test-threads=1"], text=True, capture_output=True, timeout=120, check=True)
print(result.stdout, flush=True)
assert "1 passed; 0 failed" in result.stdout, (result.stdout, result.stderr)
