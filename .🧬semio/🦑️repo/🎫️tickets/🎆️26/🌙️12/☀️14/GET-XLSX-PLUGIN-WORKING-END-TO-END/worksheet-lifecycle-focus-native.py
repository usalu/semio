"""🧪 Compile the live worksheet add emission and publication macros with narrow stand-ins."""
import pathlib
import subprocess
import sys
import tempfile

ticket = pathlib.Path(__file__).parent
editor = pathlib.Path(sys.argv[1])
macro = pathlib.Path(sys.argv[2]).read_text()
macro = macro[macro.index("#[macro_export]\nmacro_rules! bounded_native_editing_editor"):macro.index('#[path = "🛠️tool-job-factories/')]
rules = (editor / "🧭️edit-rules/🦀️.rs").read_text()
rules = rules[rules.index("pub fn finalize_sheet_identities"):rules.index("/// 📚 No document field")]
root = (editor / "🦀️.rs").read_text()
start = root.index("        XlsxEditorCommand::AddWorksheet { .. } => {", root.index("pub fn xlsx_set_cell_command_emit"))
end = root.index("        XlsxEditorCommand::RenameWorksheet", start)
arm = root[start:end]
reduce = "fn reduce(command: &XlsxEditorCommand, snapshot: &XlsxSnapshot) -> Result<Emit<XlsxMutation>, Fault> { let locale = (); match command {\n" + arm + "}}\n"
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = pathlib.Path(scratch) / "probe.rs"
    path.write_text(macro + (ticket / "worksheet-lifecycle-focus-probe.rs").read_text() + rules + reduce)
    binary = path.parent / "probe"
    subprocess.run([rustc, "--edition=2021", "-A", "dead_code", "-A", "unused_imports", "-A", "private_interfaces", str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
