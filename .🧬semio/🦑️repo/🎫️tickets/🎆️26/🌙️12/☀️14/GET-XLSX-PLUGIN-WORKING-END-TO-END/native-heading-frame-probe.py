from pathlib import Path
import shutil
import subprocess
import tempfile

repo = Path("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📊️table-model")
source = (repo / "🦀️.rs").read_text()
start = source.index("pub fn table_row_header_width")
end = source.index("/// 📏️ One column track", start)
column = source[source.index("pub fn table_column_text_span("):source.index("/// ↔️ The largest horizontal scroll")]
actual = source[start:end] + column
tests = (repo / "frozen-column-test.rs").read_text()
fixture = (repo / "heading-frame.tsv").read_text()
directory = Path(__file__).parent / "🗑️generated"
directory.mkdir(exist_ok=True)
rustc = shutil.which("rustc") or Path.home() / ".cargo/bin/rustc"
with tempfile.TemporaryDirectory(dir=directory) as temp:
    temp = Path(temp)
    (temp / "heading-frame.tsv").write_text(fixture)
    program = temp / "main.rs"
    program.write_text("mod frozen_column {\n" + (repo / "frozen-column.rs").read_text().split("\n", 1)[1] + "\n}\nuse frozen_column::column_frame;\nconst TABLE_COLUMN_WIDTH_PX: f32 = 192.;\nconst TABLE_ROW_HEADER_WIDTH_PX: f32 = 48.;\n" + actual + "\nmod tests {\n" + tests + "\n}")
    binary = temp / "headings"
    subprocess.run([rustc, "--edition=2024", "-A", "dead_code", "--test", "-o", binary, program], check=True)
    subprocess.run([binary], check=True)
