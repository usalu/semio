"""🪙️ Compiles the live escrow owner against the launcher’s admitted dependencies."""

import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

root = Path.cwd()
source = root / "🧰️framework/🔨️modules/🧵️job/📬️outcome/📦️builder/🪙️return-escrow/🦀️.rs"
log = root / ".cache/f/runs" / sys.argv[1] / "output.log"
wanted = {"semio_framework_trace", "semio_framework_value_control_contract", "semio_framework_value_retained_clone"}
searches = set()
externs = {}
for line in log.read_text().splitlines():
    if not line.startswith('{"reason":"compiler-artifact"'):
        continue
    artifact = json.loads(line)
    name = artifact["target"]["name"]
    for file in map(Path, artifact["filenames"]):
        if not file.exists():
            continue
        searches.add(file.parent)
        if name in wanted and file.suffix == ".rlib":
            externs[name] = file
assert set(externs) == wanted, externs

wrapper = r'''
#![allow(dead_code, unused_imports)]
use semio_framework_value_control_contract::{RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, ValueError, ValueRefusalKind};
#[path = %s] mod escrow;
use escrow::{OriginalReturnEscrowAmounts, OriginalReturnEscrowIdentity, OriginalReturnEscrowTable};

fn main() {
    let mut table = OriginalReturnEscrowTable::empty();
    let held = OriginalReturnEscrowAmounts { items: 1, copy_bytes: 32, work: 1, ..Default::default() };
    let identity = OriginalReturnEscrowIdentity { source: 1, source_birth: 1, recipient: 2, destination: 3, extent: 32, serial: 1, origin_epoch: 0 };
    table.reserve(identity, held).unwrap().unwrap();
    assert!(!table.awaits_handback());
    table.redeem(identity, held, Default::default()).unwrap();
    assert!(table.awaits_handback());
    let revision = table.revision();
    table.borrow_snapshot(revision).unwrap();
    assert!(table.awaits_handback());
    assert!(!table.reclaim_one().unwrap());
    table.hand_back_snapshot(revision).unwrap();
    assert!(!table.awaits_handback());
    table.borrow_snapshot(revision).unwrap();
    assert!(table.awaits_handback());
    table.abandon_unexposed_snapshot(revision).unwrap();
    assert!(!table.awaits_handback());
    assert!(table.reclaim_one().unwrap());
    assert!(table.is_empty());
    println!("Actual original escrow handback and reuse passed");
}
''' % json.dumps(str(source), ensure_ascii=False)
toolchain = re.search(r'^channel\s*=\s*"([^"]+)"', (root / "rust-toolchain.toml").read_text(), re.M)[1]
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="escrow-", dir=generated) as directory:
    work = Path(directory)
    main = work / "main.rs"
    main.write_text(wrapper)
    output = work / ("escrow.exe" if os.name == "nt" else "escrow")
    args = ["rustup", "run", toolchain, "rustc", "--edition=2021", str(main), "-o", str(output)]
    for name, file in sorted(externs.items()):
        args.extend(["--extern", f"{name}={file}"])
        metadata = file.with_suffix(".rmeta")
        if metadata.is_file():
            args.extend(["--extern", f"{name}={metadata}"])
    for directory in sorted(searches):
        args.extend(["-L", "dependency=" + str(directory)])
    code = subprocess.run(args).returncode
    raise SystemExit(code or subprocess.run([str(output)]).returncode)
