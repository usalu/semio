from pathlib import Path
import difflib

path = Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts")
source = path.read_text()
old = 'if(isHostWardenV1("Lock",held)){const lock=held as {pid:number;start:string};if(alive(lock.pid)&&(lock.start===""||wardenProcessStartV1(lock.pid,platform)===lock.start))return lock.pid;}'
new = 'if(isHostWardenV1("Lock",held)){const lock=held as {pid:number;start:string},status=processPidLivenessV1(lock.pid);if(status==="unknown")return lock.pid;if(status==="present"){const observed=wardenProcessStartV1(lock.pid,platform);if(lock.start===""||observed===""||observed===lock.start)return lock.pid;}}'
assert source.count(old) == 1
changed = source.replace(old,new)
changed = 'import {processPidLivenessV1} from "../../../../🔖️identity/🫀️pid-existence/🟦️.ts";\n' + changed
diff = difflib.unified_diff(source.splitlines(keepends=True),changed.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path))
Path(__file__).with_name("warden-lock-unknown-staged.patch").write_text("".join(diff))
