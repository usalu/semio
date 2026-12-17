"""🧪 Exercise the exact staged transaction with the real Source issuer and ledger arithmetic."""
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile
import re
import sqlite3
import subprocess
import sys

ticket=Path(__file__).parent
out=ticket/"🗑️generated"
name=sys.argv[1] if len(sys.argv)>1 else "wgpu-canvas-job-receipt-dec13"
with ZipFile(out/(name+".zip")) as z:
    receipt,=(n for n in z.namelist() if n.endswith("/🧾️retained-receipt/🦀️.rs"))
    budget,=(n for n in z.namelist() if n.endswith("/📬️outcome/🪙️budget/🦀️.rs"))
    staged_receipt=z.read(receipt).decode()
    staged_budget=z.read(budget).decode()
start=staged_budget.index(" pub fn post_conserved_retained_receipt(")
end=staged_budget.index(" pub fn record_retained(",start)
body="mod receipt {\n"+staged_receipt+"\n}\n"+(ticket/"check-canvas-job-receipt-dec13.rs").read_text()
body+="\nimpl Budget {\n"+staged_budget[start:end].replace("self.spent=state.spent", "self.state.spent=state.spent")+"\n}\n"
cache=Path(".cache/b/r/m/u/l/p43afb/debug/build").resolve()
args=[arg for d in sorted(cache.glob("*/*/out")) if d.is_dir() for arg in ("-L","dependency="+str(d))]
for name,id in (("job","f407eafd877c74fe"),("job-return-budget","bb100b39fa92d412"),("value","c2fd20ac28986b25")):
    crate="semio_framework_"+name.replace("-","_")
    path=cache/("semio-framework-"+name)/id/"out"/("lib"+crate+"-"+id)
    for ext in (".rmeta",".rlib"):
        args+=["--extern",crate+"="+str(path.with_suffix(ext))]
with TemporaryDirectory(prefix="receipt-",dir=out) as folder:
    scratch=Path(folder)
    binary=scratch/("receipt.exe" if sys.platform=="win32" else "receipt")
    rsp=scratch/"test.rsp"
    rsp.write_text("\n".join(args)+"\n")
    subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","--test",
                    "@"+str(rsp),"-","-o",str(binary)],input=body,text=True,check=True)
    run=subprocess.run([str(binary.resolve()),"--nocapture"],capture_output=True,text=True)
    print(run.stdout,end="")
    print(run.stderr,end="",file=sys.stderr)
    run.check_returncode()
    observed=tuple(map(int,re.search(r"receipt once (\d+) (\d+) (\d+) (\d+)",run.stdout).groups()))
    with sqlite3.connect(":memory:") as sql:
        row=sql.execute("""WITH actions(id, items, copied, capacity, released) AS
            (VALUES (7,2,39,128,7),(7,2,39,128,7)),
            unique_actions AS (SELECT DISTINCT * FROM actions)
            SELECT SUM(items),SUM(copied),SUM(capacity),SUM(released) FROM unique_actions""").fetchone()
        assert row==observed
    print("Both ledgers posted once; SQLite reproduced the result.")
