"""🔬 Link the staged Draw emitter receipt against the mounted external-page witness."""
from pathlib import Path
import sys

ticket = Path(__file__).parent
runner = ticket / "run-mounted-composite-external-dec12.py"
text = runner.read_text()
marker = '    session = private / "📥️raster-session.rs"\n'
assert text.count(marker) == 1
body = '''    session = private / "📥️raster-session.rs"
    emitter = out / "emitter.rs"
    from runpy import run_path
    source = run_path(str(ticket / "stage-draw-snapshot-build-close-receipt-dec12.py"))["candidate"]
    source = source.replace("use crate::Host;", "use semio_plugin::plugin_app_close_prelude::Host;", 1)
    source = source.replace("use super::{archive_plan::PlanBytes,", "use semio_plugin_document_media::{archive_plan::PlanBytes,", 1)
    emitter.write_text(source)
    parts = session.read_text().split("\\n", 1)
    assert parts[0].startswith("//!")
    marker = "archive_plan_emitter::ArchivePlanEmitter,"
    assert parts[1].count(marker) == 1
    module = f'#[path = "{emitter}"] mod snapshot_close_emitter;\\nuse snapshot_close_emitter::ArchivePlanEmitter;'
    session.write_text(parts[0] + "\\n" + module + "\\n" + parts[1].replace(marker, "", 1))
'''
text = text.replace(marker, body)
(ticket / "run-mounted-close-receipt-dec12.py").open("x").write(text)
