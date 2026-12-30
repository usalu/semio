from pathlib import Path
trace=Path("🧰️framework/🔨️modules/⏱️trace/📒️overrun-ledger/🦀️.rs").read_text()
facade=Path("🧰️framework/🔨️modules/🧵️job/🦀️.rs").read_text()
context=Path("🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs").read_text()
consumer=Path("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🎚️present-cursor-and-helpers/🦀️.rs").read_text()
assert "pub const STALLED_OVERRUN_LIMIT_US: u64 = GUEST_LIFECYCLE_TURN_CEILING_US;" in trace
assert "pub use semio_framework_job_context::*;" in facade
exports=next(line for line in context.splitlines() if line.startswith("pub use semio_framework_trace::{"))
assert "STALLED_OVERRUN_LIMIT_US" in exports, "job context must reexport the real trace constant"
outer=Path("🧰️framework/🔨️modules/🧵️job/⏱️context/🪟️facade/🦀️.rs").read_text()
package=Path("🧰️framework/🔨️modules/🧵️job/⏱️context/📦️packages/🦀️rust/🦀️.rs").read_text()
assert "🪟️facade/🦀️.rs" in package
assert "STALLED_OVERRUN_LIMIT_US" in outer.split("pub use semio_framework_job_context_step::{",1)[1].split("};",1)[0], "actual context facade must reexport the constant"
assert "semio_framework_job::STALLED_OVERRUN_LIMIT_US" in consumer
print("trace definition, job facade and real wgpu consumer linked")
