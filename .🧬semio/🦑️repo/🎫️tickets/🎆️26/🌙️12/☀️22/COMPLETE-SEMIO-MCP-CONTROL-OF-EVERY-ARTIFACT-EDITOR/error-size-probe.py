#!/usr/bin/env python3
"""📐️Appends to the decode laws of the clone perf-src a probe that prints how large the refusal types on the input and output path are; `--remove` takes it out."""
import pathlib, sys
law = pathlib.Path("/Users/ueli/Documents/semio/.cache/native-mcp/perf-src/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/🧪️tests/📏️decode-turns/🦀️.rs")
probe = """
/// 📐️ Prints the sizes of the refusal types and of the results that carry them.
#[test]
fn refusal_type_sizes(){
    use std::mem::size_of;
    macro_rules! report{($($t:ty),*$(,)?)=>{[$(format!("size {} = {}",stringify!($t),size_of::<$t>())),*].join("\\n")}}
    panic!("{}",report!(semio_framework_value::ValueError,semio_framework_value::OriginalReceivingPrimary,semio_framework_value::OriginalRetirementFailure,semio_framework_job::OriginalTurnFailure,
        Result<(),semio_framework_value::ValueError>,Result<(),semio_framework_job::OriginalTurnFailure>,Result<bool,semio_framework_job::OriginalTurnFailure>,Result<InputAdmission,OriginalTurnFailure>,
        semio_framework_value::RetainedCloneProgress,semio_framework_value::RetainedCloneStep,Result<semio_framework_value::RetainedCloneStep,semio_framework_value::OriginalReceivingPrimary>));
}
"""
text = law.read_text()
law.write_text(text.replace(probe, "") if "--remove" in sys.argv else text if probe in text else text + probe)
print("done")
