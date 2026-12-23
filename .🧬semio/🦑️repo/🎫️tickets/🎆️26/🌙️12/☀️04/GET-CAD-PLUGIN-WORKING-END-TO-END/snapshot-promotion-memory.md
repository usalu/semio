# Memory of kernel promotion (`repo run` from the stage overlay)

## Observed

Runs `20261222T224734489Z-52411-32l21a` and `41122`, log `boot-1222-234727.log`: one process promotes the entry kernel (121 files) and then kernels of about 5,000 files one after another; at the ninth the memory warden cancels it with 8238 MB of a 2048 MB grant. The log does not show footprints between kernels.

## By reading

- Every kernel of a fresh overlay store has no previous snapshot, so each one checks all of its files again: strict parse of about 3,400 code files (their whole text goes to a Node child as one JSON string), a syntax transpile of about 5,000 files, and import, schema and export checks over the same files. The kernels share most of them.
- A round at full size keeps one read session (file bytes of the whole tree) for all kernels; segmented rounds use one per kernel.
- The checks build their transpiler objects per call.

## Measured (scratch, 400 files, 4.1 MB of text, bun 1.4.2)

Resident size after running each static check three times in a row: start 49 MB, syntax 75, exports 91, imports 119, schema 119, specifiers 144. It never fell after a forced collection. Scaled to 5,000 files that is several hundred MB per kernel. This does not account for the whole 8 GB; the capture itself was not measured (the attempt did not finish within eight minutes and was stopped, so that the running boot keeps its memory).

So the cause is narrowed, not proven.

## Changed

`🏗️build/🏛️sealed/🧾️proofs/🟦️.ts`: the strict parse and the syntax check now run once per file content in a process; later kernels check only what they add. Used by `📤️promotion/🟦️.ts`. Test `🧾️proofs/🧪️tests` (two cases, run as a plain bun script). It bounds the parsed files per kernel, not the resident size.

## Open

A hard bound needs one child process per kernel, or a measurement of a whole promotion on an idle machine first (kill at a fixed footprint). Not done: import, schema and export checks still run per kernel.
