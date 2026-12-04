'''🧪 Run the canonical hash law using the actual previously built XLSX model and live overlay modules.'''
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

ticket = Path(__file__).parent
out = ticket / "🗑️generated"
xlsx = next(Path("✏️s").glob("*/🗄️stdio/🗿️artifacts/📕️xlsx"))
source = next(xlsx.rglob("🧭️revision/replacement.rs")).parent
log = (out / "xlsx-mounted-composed-command.log").read_text()
line = next(line for line in log.splitlines() if "Running" in line and "mounted-store" in line)
build = Path(re.search(r"\((/[^)]+)\)",line)[1]).parents[3]
package = "semio-s-artifact-stdio-xlsx-base-model"
library, = [p for p in (build / package).rglob("*.rlib") if p.stem.endswith(p.parents[1].name)]
externs = [arg for path in (library.with_suffix(".rmeta"), library) for arg in ("--extern", f"model={path}")]
search = [f"-Ldependency={path}" for path in sorted(build.glob("*/*/out"))]
program = '''
use model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::{MaterializedRevisionView, RevisionHashStream, XmlNode, XmlRevisionView};
mod stable { pub trait StableRevisionView: super::XmlRevisionView {} }
#[path = "INSERTION"] mod insertion;
#[path = "REPLACEMENT"] mod replacement;
use insertion::{WorksheetChildInsertion, WorksheetInsertionView};
use replacement::WorksheetCellReplacementView;
extern crate self as semio_s_artifact_stdio_xlsx_base_vocabulary;
pub mod revision { pub use super::{MaterializedRevisionView, RevisionHashStream, WorksheetCellReplacementView, WorksheetChildInsertion, WorksheetInsertionView, XmlNode, XmlRevisionView}; }
#[path = "CASES"] mod cases;
'''
for key, name in (("INSERTION","insertion.rs"), ("REPLACEMENT","replacement.rs"), ("CASES","🧪️tests/🦀️.rs")):
    program = program.replace(key, str((source / name).resolve()).replace("\\","\\\\"))
with tempfile.TemporaryDirectory(prefix="native-overlay-", dir=out) as directory:
    directory = Path(directory)
    main = directory / "main.rs"
    main.write_text(program)
    binary = directory / "native-law"
    result = subprocess.run([shutil.which("rustc"), "--edition=2024", "--test", str(main), "-o", str(binary), *externs, *search], timeout=90)
    if result.returncode:
        raise SystemExit(result.returncode)
    raise SystemExit(subprocess.run([str(binary)], timeout=25).returncode)
