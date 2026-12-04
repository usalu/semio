"""🧪 Run the exact CAD STL size law against the current pure sniffing source."""

import hashlib
import os
import re
from pathlib import Path
import subprocess

TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
CAD = Path("✏️s/🔌️plugins/📐️cad")
LAW = "sniff_never_overflows_on_a_huge_triangle_count"


def read_sources():
    module = next(CAD.glob("**/🚪️io/🛡️import-admission/🦀️.rs"))
    law = module.parent.parent / "🧪️tests/🔬️unit/🦀️.rs"
    return {path: path.read_bytes() for path in (module, law)}


def exact_sniff_source(module):
    const = re.findall(r"^pub const CAD_IMPORT_SNIFF_BYTES: usize = \d+;$", module, re.MULTILINE)
    assert len(const) == 1
    _, checked_size = module.split("pub fn cad_import_stl_binary_bytes(")
    assert checked_size.count("//#endregion 🔖️Limits") == 1
    checked_size = "pub fn cad_import_stl_binary_bytes(" + checked_size.split("//#endregion 🔖️Limits")[0]
    _, formats = module.split("//#region 🔖️Format")
    formats, _ = formats.split("//#endregion 🔖️Format")
    return "\n".join([const[0], checked_size, formats])


def main():
    before = read_sources()
    module, law = (text.decode("utf-8") for text in before.values())
    marker = f"#[test]\nfn {LAW}()"
    _, test_body = law.split(marker)
    assert test_body.rstrip().endswith("}") and "#[test]" not in test_body
    generated = GENERATED / "stl-sniff-live"
    generated.mkdir(exist_ok=True)
    source = generated / "probe.rs"
    source.write_text("mod import_admission {\n" + exact_sniff_source(module) + "\n}\n" + marker + test_body)
    suffix = ".exe" if os.name == "nt" else ""
    target = generated / ("probe" + suffix)
    candidates = sorted((Path.home() / ".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc" + suffix))
    assert len(candidates) == 1, "one installed workspace Rust toolchain required"
    subprocess.run([str(candidates[0]), "--edition=2024", "--test", "-A", "dead_code", str(source), "-o", str(target)], check=True)
    assert before == read_sources(), "CAD import source or test changed while compiling"
    test = subprocess.run([str(target), LAW, "--exact", "--test-threads=1"], capture_output=True, text=True, check=True)
    print(test.stdout, end="")
    assert f"test {LAW} ... ok" in test.stdout and "test result: ok. 1 passed;" in test.stdout
    assert before == read_sources(), "CAD import source or test changed while running"
    for path, data in before.items():
        print(f"{hashlib.sha256(data).hexdigest()} {path}")


if __name__ == "__main__":
    main()
