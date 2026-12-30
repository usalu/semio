from pathlib import Path
import json
import re
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
live = (Path(sys.argv[1])/"🖼️page-picture/🦀️.rs").read_text()
cases = json.loads((ticket/"pdf-polygon-rows-cases.json").read_text())

def extract(regex):
    return re.search(regex + r"[\s\S]+?^\}",live,re.M)[0]

helpers = [
    re.search(r"^const SUBROWS:.*;",live,re.M)[0],
    extract(r"^struct Mask \{"),extract(r"^impl Mask \{"),
    extract(r"^struct Picture \{"),extract(r"^impl Picture \{"),
    extract(r"^struct RectCoverage \{"),extract(r"^impl RectCoverage \{"),
    extract(r"^enum MaskCoverage \{"),extract(r"^struct BlendSpan \{"),extract(r"^impl BlendSpan \{"),
]
preamble = r'''
type Point = (f64,f64);
type Contour = Vec<Point>;
#[derive(Debug)]
enum PageRasterError{Capacity}
'''
db=sqlite3.connect(":memory:")
oracle = db.execute("with offsets(f) as (values(0.125),(0.375),(0.625),(0.875)) select avg(max(0.0,min(14.0,16.0-(2.0+f))-13.0)) from offsets").fetchone()[0]
vectors = []
for width,height,contours in cases:
    values = ",".join("vec!["+",".join(f"({float(x)!r},{float(y)!r})" for x,y in contour)+"]" for contour in contours)
    vectors.append(f"compare({width},{height},&[{values}]);")
unit = "\n".join([preamble,*helpers,(ticket/"pdf-polygon-rows.rs").read_text(),
    (ticket/"pdf-polygon-rows-driver.rs").read_text().replace("CASES","\n".join(vectors)).replace("ORACLE",repr(oracle))])
with tempfile.TemporaryDirectory(prefix="polygon-rows-",dir=ticket/"🗑️generated") as d:
    work=Path(d)
    source=work/"rows.rs"
    source.write_text(unit)
    out=work/("rows.exe" if sys.platform=="win32" else "rows")
    rustc=["rustup","run","nightly-2026-07-20","rustc","--edition=2021",str(source),"-Awarnings"]
    subprocess.run(rustc+["-O","-o",str(out)],check=True)
    subprocess.run([str(out)],check=True)
    subprocess.run(rustc+["--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","-o",str(work/"rows.rmeta")],check=True)
print(f"{len(vectors)*2} exact dense winding-rule comparisons, SQLite triangle sample, 40M bounded scanline extent")
