from argparse import ArgumentParser
from pathlib import Path
import json
import re
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
workspace = Path.cwd()
parser = ArgumentParser()
parser.add_argument("compiler", type=Path)
parser.add_argument("--before", type=Path)
options = parser.parse_args()
source = Path("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️layer-model/🦀️.rs")
fixture = json.loads((ticket / "layer-defaults.json").read_text())
with sqlite3.connect(":memory:") as database:
    expected = database.execute("select cast(? as real), case when ? then 'true' else 'false' end", (fixture["defaultOpacity"], fixture["defaultVisible"])).fetchone()
trees = [(workspace, True)]
if options.before is not None:
    trees.insert(0, (options.before, False))
for tree, supported in trees:
    model = (tree / source).read_text()
    functions = [re.search(r"pub (?:const )?fn " + name + r"\(\) -> \w+ \{[^}]+\}", model).group() for name in ("default_one", "default_true")]
    with tempfile.TemporaryDirectory(prefix="defaults-", dir=ticket / "🗑️generated") as temporary:
        temporary = Path(temporary)
        code = temporary / "check.rs"
        binary = temporary / ("check.exe" if sys.platform == "win32" else "check")
        code.write_text("\n".join(functions) + "\nconst OPACITY: f64 = default_one();\nconst VISIBLE: bool = default_true();\nfn main(){println!(\"{:?} {}\",OPACITY,VISIBLE);}\n")
        result = subprocess.run([options.compiler, "--edition=2021", code, "-o", binary], capture_output=True, text=True)
        if supported:
            assert result.returncode == 0, result.stderr
            values = subprocess.check_output([binary], text=True).split()
            assert (float(values[0]), values[1]) == expected, values
            print("Live Raster defaults compile in const context and match the SQLite fixture")
        else:
            assert result.returncode != 0 and result.stderr.count("error[E0015]") == 2, result.stderr
            print("Reproduced both Raster const-default compiler errors")
