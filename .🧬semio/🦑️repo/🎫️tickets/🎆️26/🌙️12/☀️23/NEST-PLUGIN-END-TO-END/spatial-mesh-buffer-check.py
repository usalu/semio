"""Check the slice validator against the renderer's valid and malformed fixture."""

import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d")
fixture = json.loads(next(root.glob("**/mesh-stream.json")).read_text())
positions = fixture["positions"]
valid = fixture["indices"]
invalid = fixture["invalidIndices"]
assert len(positions) % 3 == len(valid) % 3 == 0
assert all(0 <= index < len(positions) // 3 for index in valid)
assert any(index >= len(positions) // 3 for index in invalid)
codec = next(root.glob("**/🧵️mesh-formats/🦀️.rs")).read_text()
production = codec[codec.index("    pub fn validate_buffers("):codec.index("    /// 🔺️ Corner points")]
prelude = """
#[derive(Debug)]
enum CodecError { BufferLength { len: usize }, NonFinite { at: usize },
    TooLarge, IndexOutOfRange { at: usize, index: u64 } }
"""
main = f"""
fn main() {{
    let positions = {list(map(float, positions))!r};
    assert!(validate_buffers(&positions, &{valid!r}).is_ok());
    assert!(matches!(validate_buffers(&positions, &{invalid!r}), Err(CodecError::IndexOutOfRange {{ .. }})));
    assert!(matches!(validate_buffers(&positions[..2], &{valid!r}), Err(CodecError::BufferLength {{ len: 2 }})));
    assert!(matches!(validate_buffers(&[0.0, f64::INFINITY, 0.0], &[]), Err(CodecError::NonFinite {{ at: 0 }})));
}}
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with TemporaryDirectory(dir=generated) as temp:
        binary = Path(temp).resolve() / "validate"
        subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", "-Awarnings", "-o", str(binary), "-"], input=prelude+production+main, text=True, check=True)
        subprocess.run([str(binary)], check=True)
finally:
    if not any(generated.iterdir()):
        generated.rmdir()
print("Borrowed mesh validation passed valid, out-of-range, truncated, and nonfinite buffer cases.")
