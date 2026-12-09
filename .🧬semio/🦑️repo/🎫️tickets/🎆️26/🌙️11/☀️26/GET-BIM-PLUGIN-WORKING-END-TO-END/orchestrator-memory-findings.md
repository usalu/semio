# Playground orchestrator memory: findings and fixes (2026-12-06)

## Measurement

`orchestrator-memory-profile.ts` is a bun preload (`BUN_OPTIONS="--preload ..."`, `SEMIO_MEMPROF_DIR=<dir>`). Every 5 s it appends RSS, heap, external and array-buffer sizes of the playground process to `🗑️generated/memprof/<pid>.jsonl`; every 30 s it adds JSC `heapStats()` object-type counts. Launch 11 (`dec6-native-desktop-11.log`) was the profiled run.

| Phase | RSS | JS heap | Objects |
|---|---|---|---|
| Start to cargo preparation (t < 100 s) | 320-570 MB | ~215 MB | ~1 M |
| Run-source snapshot capture (176 141 files, 68 s) | up to 2165 MB | up to 1732 MB | 3.7 M |
| After capture | 250-530 MB | ~600 MB falling | n/a |

Object-type counts at the peak (t = 152 s): 2.99 M strings, 1.09 M plain objects, 570 k arrays, 225 k BigInts, 179 k promises. BigInts are the `lstat({bigint:true})` stats of the file inventory. The retained set is therefore the whole-tree inventory of the checkout snapshot capture, not cargo JSON buffering (612 compiler-artifact messages are about 1.5 MB) and not log accumulation. The capture runs in the orchestrator process, so its transient peak is the process peak the warden compares against the 768 MB grant.

## Retainers, by owner

`🔨️modules/📁️filesystem/🧾️observation/🔁️churn/📸️snapshot/🟦️.ts` (stable tree observer):

1. The confirmation pass built a second complete walk (`confirmWalk` kept `first` and `second`, two full inventories with one stat entry, one stamp string and one identity string per file) and compared them afterwards. It now walks once with `expected = first`, comparing entry by entry without retaining the second inventory; a count check keeps the "vanished" refusal.
2. Every entry carried a separate `identity` string (`dev:ino`). It is now derived from the stamp (`identityOf`), one string fewer per file and per walk.
3. The result was built through `new Map(paths.map(...))`, a 176 k tuple array. It is now filled in place.

`🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts` (capture):

4. `sortCheckoutRows` encoded every path to a `Buffer` and wrapped each row in an object just to sort. It now sorts the rows in place by `compareUtf8PathsV1`, an allocation-free UTF-8 byte-order comparator (UTF-16 units with the surrogates moved above the other BMP units).
5. The observer result (`seen.files`, `seen.directories`) and the staged-path sets (`stagedLeaves`, `stagedDirectories`, `createdDirectories`, absolute path strings per file) stayed reachable until the end of the seal. The observation now runs in an inner async scope that returns only the captured rows, directories and attempt count, and the staged sets are cleared right after it.

Not changed: the returned `CheckoutSnapshotV1.rows` array (176 k row objects) stays on the result for its callers; the run-source helper and the component driver return only `{root, origin, digest}`, so nothing retains it after the capture.

## Tests

- `🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/🟦️.ts`: new test "path order compares UTF-8 bytes without encoding and agrees with Buffer.compare" over the language-agnostic vector `canonical-order.json` (combining forms, BMP, supplementary), checked against the platform `Buffer.compare`.
- The existing observer contract tests (`🔁️churn/🧪️tests/📸️snapshot/🟦️.ts`) cover the confirmation pass (appeared, vanished, bytes, identity, settle).
- A hard heap bound is not pinned: the process peak depends on the host's allocator and file count, so a numeric RSS assertion would be flaky. The structural properties above are pinned instead.

## Result

Re-profile with the preload after this change: see the results table in the ticket's `playground-snapshot-builds.md`.

## Launch 11 failure: AggregateError "Compiler body and image reader close failed"

Inner errors, read from `dec6-native-desktop-11.log`:

1. `Cargo artifact build failed: ...🖨️describe/📦️packages/🦀️rust/Cargo.toml: Cargo process terminated by SIGTERM`.
2. `Partition cache operations and dependency close failed`, both members `playground:components stopped: the maximum duration of 240 min derived from its declared cost (0 unit(s)) is reached.`

So the wrapper only reported the consequence: the nonrenewable 240 min maximum of `playground:components` expired, the deadline killed the running cargo, and the image/partition close then failed with the same expiry. The run did not compute for 240 min; it spent most of it held back. The log shows repeated `[admission] unit ... is held back: the host warden is at level danger` lines, while the queue was deadlocked behind a 5600 MB graph plan.

Root cause: the action deadline credits declared admission waits against its maximum (`admissionWaitedMillisecondsV1`, fed by `beginAdmissionWaitV1`), but only the capacity lease acquisition declared such a wait. The compile-unit admission broker (`🏗️native-build/🎟️admission/🟦️.ts`) held units back for the warden, swap and availability without declaring it, so every minute of a host-pressure hold spent the maximum.

Fix at the owner: the broker now opens one admission wait as soon as any unit is held back by the host and closes it when no unit is held (and on `close`). Test: `🎟️admission/🧪️tests/🧯️available/🎫️broker/🟦️.ts`, "a unit held back by the warden counts as a declared admission wait ...".
