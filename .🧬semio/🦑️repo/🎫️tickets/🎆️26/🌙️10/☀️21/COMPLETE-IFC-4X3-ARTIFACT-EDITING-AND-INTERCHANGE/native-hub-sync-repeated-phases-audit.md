# Hub sync repeated fleet publications: bounded read

Read-only review of the existing run 20261228T164204601Z-11291-c1sewc and the current first-party owner. No duplicate watcher, process signal, sync, setup, capacity probe or repair was started. This records a point-in-time observation, not terminal status.

## What the receipt proves

The run metadata names repo dependencies sync --scope 🌎️hub, PID 11291, state running and stdout/stderr completeness pending at receipt 20261228T171240692Z-65593-x7jkuy. In its already-existing merged log, two complete sequences report root, ✏️s and 🌎️hub fleet-install publish events followed by current-dependency-fleet-seed published 3 / present 0 / failed 0 (log lines 1619–2212 and 4742–5055 in the snapshot). The root key and byte total and ✏️s key and byte total repeat exactly; that alone does not establish byte-for-byte identical artifacts or why a manifest was not counted present.

The first run also progressed beyond the first seed: it published dependency-concurrency pointers for root, ✏️s and Hub at lines 2661–2665. At lines 4481–4482 the owner explicitly reports “The original cache store was replaced; retry the operation” and “Restarting with the current implementation (1 of 6).” The subsequent log says the dependency implementation was promoted to sealed snapshot 1880d1e81391 and the replacement runs inside the retained sync grant (4483–4507). This establishes an owner-declared bounded re-execution and nested replacement, not evidence of infinite recursion. One such restart marker was present in the inspected snapshot (20261228T171348797Z-67638-diq7og).

In the replacement-era log, a further root and ✏️s fleet publication appeared at 5282 and 5414. The ✏️s bounded counter advanced through 590/1031 to 1031/1031 and then emitted publish (20261228T171246928Z-65811-d4bc8c). That is actual progress through one reported enumeration, not proof that the whole sync finished. Heartbeats at differing elapsed times represent concurrent parent/replacement lifetimes in the merged output; a heartbeat is not a completion receipt. No conclusion is made about subsequent log lines.

## Owner semantics and remaining uncertainty

⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts:1214–1226 defines produce for build or publish and calls seedFleetInstalls in either phase. Lines 1253–1264 run the build phase and then the publish phase under ownership custody; 1266–1272 permit a separately bounded retry only for recognized safe retry conditions. Consequently repeated seeding can be the declared two-phase workflow and a restart repeats some completed work. The merged output does not label each seed event with its produce phase or PID, so this audit does not claim exact phase-to-event attribution or that re-packing is strictly necessary.

The first-party fleet owner ⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🟦️.ts:317–328 checks an existing manifest before packing; its seed wrapper at 541–549 tests for a present manifest and otherwise calls publish. The repeated published/present counts show the lookup path did not classify those attempts as present; they do not prove why, whether the store changed, whether the pack contents are identical, or whether the source has an efficiency defect. A diagnostic would need the owner-captured context and lookup result; no remote or store probe was attempted.

## Safe next step

Let the existing supervisor and owner complete their bounded retry, and consume its terminal receipt rather than starting a competing sync or stopping it on elapsed time. The owner can investigate if its existing receipt eventually shows another restart, a terminal error, or absence of forward phase progress; a later read-only status check after terminal completion should authenticate the result before the separate image/setup route. The evidence supports “bounded progress plus one explicit restart,” not a success or a self-recursion diagnosis.

Relevant source/receipt reads: 20261228T171300470Z-66227-l1qq4k, 20261228T171326699Z-67046-pqr01f, 20261228T171332621Z-67220-jnc0nr, 20261228T171343323Z-67524-cjt7x8 and 20261228T171426836Z-68591-zkyllz.
