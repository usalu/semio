from pathlib import Path
import re
import subprocess
import sys
from openpyxl.utils.cell import range_boundaries

source=Path(sys.argv[1]).resolve()
binary=Path(sys.argv[2]).resolve()
compiler=subprocess.check_output(["rustup","which","rustc"],text=True).strip()
subprocess.run([compiler,"--edition","2024","--crate-name","xlsx_range_numeric","--test",str(source/"🦀️.rs"),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
fixture=source/"🧪️tests/🔬️range/cases.tsv"
rows=fixture.read_text().splitlines()
for line in rows:
    formula, first_row, first_col, last_row, last_col, *_=line.split("\t")
    address=re.match(r"\$?[A-Za-z]+\$?\d+:\$?[A-Za-z]+\$?\d+",formula).group()
    start_col,start_row,end_col,end_row=range_boundaries(address)
    assert (min(start_row,end_row),min(start_col,end_col)-1,max(start_row,end_row),max(start_col,end_col)-1)==tuple(map(int,(first_row,first_col,last_row,last_col))),line
print(f"openpyxl agrees with all {len(rows)} range coordinates")
