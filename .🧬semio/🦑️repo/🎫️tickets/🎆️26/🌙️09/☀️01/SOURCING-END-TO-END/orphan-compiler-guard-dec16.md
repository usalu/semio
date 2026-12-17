# Orphan Lane Compiler Guard

The orphan planner and collector now consider the existing compiler-lock probe for unrecorded lanes. Both dry-run and applied collection pass the same guard, and the direct pool reaper defaults to the real compiler probe. Applied removal checks it again inside the lane collection claim before publishing custody or deleting the lane. This protects the reproduced case of an independently held Cargo lock, including when a compiler appears after the initial plan. Once the compiler releases its lock, an otherwise eligible orphan can be reaped.

The independent language-neutral corpus and Python oracle cover the active-compiler verdict; a real child holds Cargo’s profile lock for dry-run, apply and direct reaping, and another focused case simulates the state change between planning and claimed removal. The updated suite was red 7/10 (`20261216T174235039Z-92692-kx8mwa`) and green 10/10 with 65 assertions (`20261216T174302120Z-93106-l5vy6u`). No snapshot-promotion command, Hub stop or new build was started for this fix.

The existing compiler probe tests and releases the profile lock: the recheck narrows the race, but does not reserve an independent compiler’s lock throughout deletion. A separate lock-custody design is needed to prevent an unrelated unmanaged compiler starting after that recheck; this change does not claim that stronger guarantee. The stalled wrapper’s synchronous pre-spawn call remains unlocalized, so any bounded termination/read guard remains a separate design, not a speculative runtime change.

Product files under `🗃️unit-cache`: `🧵️lane/🏊️pool/🟦️.ts`, `🧹️gc/🧵️lanes/🟦️.ts`. Test files: `🧵️lane/🏊️pool/🧪️tests/🧟️lane-reaping/🟦️.ts`, `🔣️.json`, `🐍️.py`.
