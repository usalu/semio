"""🧩 Stage exclusive XLSX array-create factory registration for all mounted profiles."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
xlsx = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets")
base_export = "semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::array_creation_work"
factory = "XlsxArrayCreationFactory"


def stage(text, base):
    """🔧 Assign create-array-formula to the shared resumable factory exactly once."""
    current_roster = 'tools: ["set-cell", "set-array-formula", "create-array-formula"],'
    assert text.count(current_roster) == 1
    text = text.replace(current_roster, 'tools: ["set-cell", "set-array-formula"],')
    start = text.index("    semio_s_artifact_stdio_contract::snapshot_details_editor_support! {")
    end = text.index("\n    }", start)
    registration = text[start:end]
    assert registration.count("        bounded_native: true") == 1
    owner = "array_creation_work" if base else base_export
    registration = registration.replace("        bounded_native: true", f"""        bounded_native: true,
        native: {{
            factory_name: "{factory}",
            factory_type: {owner}::{factory}<Self>,
            contract: {owner}::{factory}::<Self>::CONTRACT,
            build: {owner}::build_xlsx_array_creation_job::<Self>,
            tools: ["create-array-formula"]
        }}""")
    text = text[:start] + registration + text[end:]
    assert 'tools: ["create-array-formula"]' in registration
    assert 'tools: ["set-cell", "set-array-formula"],' in text
    assert '"set-cell" | "set-array-formula" | "create-array-formula" =>' in text
    return text


if __name__ == "__main__":
    rustc = shutil.which("rustc")
    assert rustc is not None
    profiles = ("🧱️base", "🔒️strict", "🌉️transitional")
    with tempfile.TemporaryDirectory(prefix="array-routes-", dir=ticket / "🗑️generated") as work:
        for index, profile in enumerate(profiles):
            editor = xlsx / profile / "✏️editor/🦀️.rs"
            output = Path(work) / f"editor-{index}.rs"
            output.write_text(stage(editor.read_text(), index == 0))
            subprocess.run(
                [rustc, "--edition=2021", "--crate-name", "xlsx_route", "-Zunpretty=ast-tree", str(output)],
                env={**os.environ, "RUSTC_BOOTSTRAP": "1"}, stdout=subprocess.DEVNULL,
                check=True, timeout=25,
            )
            print(profile, "exclusive staged routing and syntax checked")
