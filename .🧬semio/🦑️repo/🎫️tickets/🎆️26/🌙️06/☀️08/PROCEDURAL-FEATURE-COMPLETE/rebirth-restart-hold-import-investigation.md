# Rebirth restart-hold import investigation

The current rebirth ports import `./restart-holds.ts`, which is absent from the directory. A search of all TypeScript files below repo modules found no other definition of `requireNoCompilerRestartHoldsV1`. The imported function is passed to `retireRepositoryCacheStoreFundedChildStorageV1` as its `beforeRetirement: (root: string) => void` callback. The store delegates it to the funded partition retirement.

The existing `laneRestartHeldV1(root, id, nowMs)` checks one lane; it is not an aggregate retirement guard. `compilerLeftoverHoldersV1` detects live process holders via leases, locks and open files, so it does not establish that an idle restart hold is absent. The rebirth flow releases its exclusive gate before funded retirement, making the callback placement material. No unambiguous aggregate, mount-root traversal, error contract, or independent oracle was found in the inspected code.

No source was changed: removing the callback or substituting a made-up scan would risk retiring held compiler state. No import or test passed; native Cargo/build was not run. The missing module remains a blocker for current-source preparation.

## Repair and verification

The owner contract was established: funded retirement passes the actual image root to the callback while exclusive image maintenance is held, and compiler launch and recovery derive their unit cache with `unitCacheRootV1`. The rebirth ports now bind that root to a strict guard under the lane metadata owner. The guard checks the canonical pool lane ID predicate, skips the reserved lane and metadata-absent lanes, refuses filesystem errors and invalid or symlinked metadata, and refuses holds strictly later than the current time. No fallback or no-op guard was added.

The schema-backed neutral fixture covers absent, expired, equal-time and active holds. The focused Bun test compares the verdicts with SQLite and checks empty, reserved, corrupt and symlink cases: 2 passed, 15 assertions, registered run `20261227T004719734Z-84605-kjk0vc`, exit 0. The coordinator independently imported the actual rebirth ports through registered Bun, run `20261227T004630860Z-83091-oq8q5i`, exit 0. The initial local `repo test-file` and registered Bun import requests waited on host capacity; no Cargo or build was run by this investigation.

Files changed: lane owner `🧵️lane/🟦️.ts`, lane retirement guard `🧵️lane/🛡️retirement/🟦️.ts`, fixture/schema and test under `🧵️lane/🧪️tests/🛡️retirement`, rebirth `⚙️ports.ts`, and this report.
