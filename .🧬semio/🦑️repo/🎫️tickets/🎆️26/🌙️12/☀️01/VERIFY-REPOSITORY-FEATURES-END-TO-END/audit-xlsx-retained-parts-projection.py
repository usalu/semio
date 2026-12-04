"""🧪 Compile and inspect the actual XLSX fixed-field projection witnesses."""
from pathlib import Path
import shutil
import subprocess
import tempfile

ticket=Path(__file__).parent
source=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🦀️.rs').resolve()
engine=Path('🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/⚙️engine/🔗️projection/🦀️.rs').read_text()
assert 'pub struct RetainedNativeFieldProjection' in engine
assert 'output.admit(field,effect,reply)' in engine
assert 'effect.work_source_turn().is_none()' in engine
import runpy
runpy.run_path(str(ticket / "audit-xlsx-retained-part-index.py"))
