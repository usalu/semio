"""🐧 Prepare the original mixed-process witness for bundling into the Linux guest."""
from pathlib import Path
ticket=Path(__file__).resolve().parent
root=next(parent for parent in ticket.parents if (parent/"Cargo.toml").is_file())
source=(ticket/"verify-queue-fairness-interop.ts").read_text()
original="const {acquireQueuedResourceLease, resourceLeasePathV1, resourceQueueClaimV1} = await import(pathToFileURL(modulePath).href);"
assert original in source
module=(root/"🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts").as_posix()
source=source.replace(original,"import {acquireQueuedResourceLease, resourceLeasePathV1, resourceQueueClaimV1} from \""+module+"\";")
source=source.replace("const generated = join(import.meta.dir, \"🗑️generated\");","const generated = \"/work/g\";")
(ticket/"🗑️generated/linux-queue-interop.ts").write_text(source)
