# 🕒️ Dev Launch Phase Timeline

Read-only audit of the launch logs in `🗑️generated/`. No source files were modified and no git command was run.

Sources (all under `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/`):

- `sourcing-dev-settled-5.log` (14 MB, 49,767 lines), exit 1
- `sourcing-dev-settled-3.log` (17.7 MB, 60,391 lines), exit 130 (SIGINT)
- `sourcing-current-ingress-main.log` (6.5 MB, 22,925 lines), exit 0
- `presence-hub-retained-cf.log` (9.7 MB, 29,700 lines), exit 1

## Method and limits

- The logs carry **no per-line timestamps**. Wall-clock per launch comes from the `.birth` file (start) and the `.exit` file mtime (end). Within a launch, ordering is by line number and durations come from `[phase]`, `[cargo-timings]`, `elapsedMs` in the JSON progress records, and the `waited N s` / `after N s` fields of `[admission]` and `[capacity]` lines.
- The `[phase] ... within=cargo` rows are nested inside the `cargo` phase. Their sums (`unit:compile`, `unit:wait`, ...) are **summed over parallel units**, so they are work or queue time, not wall time. Effective concurrency below is the summed work divided by Cargo wall time.
- `[admission] ... waited N s` lines repeat the cumulative wait of the same unit. Per-unit maxima are used below, then summed.
- "Unattributed" means wall time the logs do not time (mainly source reading and overlay preparation before Cargo; the logs only report elapsed for the waits).

## Launch summary

| Launch | Start (birth) | End (exit file) | Wall | Exit | Cargo describe phase | Native prototype builds | Outcome |
|---|---|---|---|---|---|---|---|
| settled-3 | 08:25:04 | 11:11:22 | 9,977 s (2 h 46 min) | 130 | 1,440 s | 00: 2,151 s, 24: 1,411 s, 25: 445 s, 26: 636 s (all exit 0) | SIGINT after ~22 min of the final native build; 1 failure reported |
| ingress-main | 06:39:37 | 09:11:15 | 9,097 s (2 h 32 min) | 0 | 5,602 s | 00: 3,052 s (exit 0) | Success |
| settled-5 | 13:33:45 | 14:33:37 | 3,592 s (60 min) | 1 | 1,364 s | 00: 730 s, 24: 229 s, 25: 55 s, 26: 54 s (all exit 101) | Compile error in `semio-plugin-instance-render`, then overlay space refusal |
| presence-hub-retained-cf | 09:30:53 | 15:26:59 | 21,366 s (5 h 56 min) | 1 | 21,137 s | none reached | Cargo for `🌎️hub` took 99% of wall; then source authority error and compile error in `semio-s-artifact-stdio-xlsx-worksheet-pin` |

## Phase timeline per launch

Line numbers are the first and last occurrence in the file. `wait` is queue, admission, lease, overlay or fleet time. `work` is capture, Cargo, publish or build time.

### settled-5 (exit 1, 3,592 s)

| Stage / resource | Lines | Duration | Wait | Work |
|---|---|---|---|---|
| Retained preparation: overlay-copy (shared) | 8 to 166 | 89 s (single wait) | 89 s | |
| Retained preparation: overlay-proof | 167 to 217 | 33 s | 33 s | |
| Source reading and admission (status lines, untimed) | 1,817 to 47,647 | not timed | | not timed |
| Cargo planning capture (shared, 37 runs) | 1,738 to 47,620 | 60 s total | 60 s | |
| Artifact capture (exclusive, 576 records) | 11,883 to 13,703 | 28 s | | 28 s |
| Cargo preparation (`generate`, `prepare`) | 237 to 368 | short | | short |
| Cargo target recipe inputs | 5,343 to 12,208 | short | | short |
| Cargo JSON compiler artifacts (596) | 7,671 to 10,624 | within cargo | | within cargo |
| Cargo describe task `cargo` phase | 13,338 to 13,377 | 1,364 s | 0.2 s (`wait:capacity`) | 1,364 s |
| Cargo provenance observe / seal / consume | within cargo window | 23 s, 2 s, 35 s | | 60 s |
| Native prototype `00-lean` (hub) | 13,766 to 43,980 | 730 s, exit 101 | | 730 s |
| Native prototype `24-lean` (slabs) | to 45,798 | 229 s, exit 101 | | 229 s |
| Native prototype `25-lean` (windows) | to 47,605 | 55 s, exit 101 | | 55 s |
| Native prototype `26-lean` (beams) | to 49,411 | 54 s, exit 101 | | 54 s |
| Source overlay space wait (`playground:overlay-space`) | 49,532 to 49,762 | max 119 s, then refusal | 119 s | |
| Capacity and broker queue (65 queue lines, 44 units) | 7,885 to 43,977 | per-unit max summed 2,192 s, max 277 s | overlaps the builds | |
| Unattributed (before Cargo, source reading, overlay) | | about 1,040 s | | |

Cargo describe breakdown (`[phase]`):

- `cargo:frontend` 4,263 s, `cargo:codegen` 307 s, `cargo:unsplit` 508 s, `cargo:critical` 275 s over 29 units
- `unit:compile` 4,186 s summed over 577 units (average 7.3 s)
- `unit:publish` 26 s, `unit:lookup-fleet-miss` 49 s over 117, `unit:restore-fleet` 11 s over 4, `unit:restore-local` 0.4 s over 15
- Pre-Cargo steps: `setup` 5.7 s, `plan:sources` 7.0 s, `plan:graph` 5.2 s, `recheck:graph` 23.8 s, `ledger` 4.4 s

Effective concurrency: about 3.1 (summed work 4,272 s / Cargo wall 1,364 s).

### settled-3 (exit 130, 9,977 s)

| Stage / resource | Lines | Duration | Wait | Work |
|---|---|---|---|---|
| Retained preparation: overlay-copy (shared, 2 runs) | 103 to 49,329 | 270 s total, max 168 s | 270 s | |
| Retained preparation: overlay-proof | 404 to 49,404 | 92 s | 92 s | |
| Retained preparation: overlay-space | 10 to 49,144 | 58 s | 58 s | |
| Cargo planning capture (54 runs) | 2,110 to 58,485 | 199 s total | 199 s | |
| Artifact capture (exclusive) | 11,955 to 49,020 | 46 s | | 46 s |
| Source reading (status lines, untimed) | 2,189 to 58,511 | not timed | | not timed |
| Cargo describe `cargo` phase | 13,595 to 13,641 | 1,440 s | 0.3 s (`wait:capacity`) | 1,440 s |
| Cargo compile units (594) | within cargo | 6,175 s summed (average 10.4 s) | | 6,175 s |
| Cargo unit wait | within cargo | 341 s summed over 27 units | 341 s | |
| Native prototype `00-lean` (hub) | from 14,031 | 2,151 s, exit 0 | | 2,151 s |
| Native prototype `24-lean` (slabs) | later | 1,411 s, exit 0 | | 1,411 s |
| Native prototype `25-lean` (windows) | later | 445 s, exit 0 | | 445 s |
| Native prototype `26-lean` (beams) | later | 636 s, exit 0 | | 636 s |
| Final native run (416 units) | to 60,390 | 1,342 s, 1 failure | | 1,342 s |
| Broker queue (130 lines, 41 units) | 8,756 to 48,957 | per-unit max summed 3,298 s, max 487 s | 3,298 s (overlapping) | |
| Memory pressure raised | 8,739 to 10,672 | 32 events, growth max 27 s | | |
| Unattributed | | about 3,890 s | | |

Cargo describe breakdown:

- `cargo:frontend` 5,904 s, `cargo:codegen` 388 s, `cargo:unsplit` 248 s, `cargo:critical` 781 s over 15 units
- `unit:compile` 6,175 s over 594 units, `unit:publish` 37 s, `unit:lookup-fleet-miss` 21 s over 583, `unit:restore-fleet` 0.2 s over 1, `unit:restore-local` 0.2 s over 1
- Effective concurrency about 4.3 (summed work 6,233 s / Cargo wall 1,440 s)

### sourcing-current-ingress-main (exit 0, 9,097 s)

| Stage / resource | Lines | Duration | Wait | Work |
|---|---|---|---|---|
| Planning capture (54 runs) | 47 to 19,937 | 52 s total | 52 s | |
| Artifact capture (exclusive, 1,297) | 9,989 to 22,626 | 48 s | | 48 s |
| Capacity: not enough free memory (21), memory pressure (9) | 6,007 to 8,483 | growth max 28 s | | |
| Cargo JSON compiler artifacts (596) | 5,995 to 8,730 | within cargo | | |
| Cargo describe `cargo` phase | 11,448 to 11,487 | 5,602 s | | 5,602 s |
| Cargo compile units (502) | within cargo | 26,382 s summed (average 52.6 s) | | 26,382 s |
| Cargo unit wait | within cargo | 20,457 s summed over 647 waits | 20,457 s | |
| Cargo fleet restore (48), local restore (46), fleet miss lookup (390) | within cargo | 88 s, 3 s, 42 s | 42 s | 91 s |
| Broker queue (42 lines, 37 units) | 6,558 to 21,870 | per-unit max summed 1,382 s, max 154 s | overlapping | |
| Native prototype `00-lean` (hub) | 11,914 to 21,902 | 3,052 s, exit 0 | | 3,052 s |
| Final native run (965 units) | to 22,919 | 3,237 s, 0 failures | | 3,237 s |
| Unattributed | | about 440 s | | |

Cargo describe breakdown: critical path 2,201 s over 41 units. Effective concurrency about 4.7 (summed work 26,545 s / 5,602 s).

### presence-hub-retained-cf (exit 1, 21,366 s)

| Stage / resource | Lines | Duration | Wait | Work |
|---|---|---|---|---|
| Hub source admission (1,601 units, read and cfg phases) | 13,254 to 14,001 | untimed | | untimed |
| Cargo target recipe inputs | 14,001 to 26,198 | short | | short |
| Cargo JSON compiler artifacts (1,896, all `fresh:false`) | 20,927 to 25,835 | within cargo | | |
| Cargo describe `cargo` phase | whole run | 21,137 s | 4,576 s summed (unit wait, 119) | 18,994 s compile summed |
| Unit compile | within cargo | 18,994 s over 1,896 units (average 10.0 s) | | 18,994 s |
| Unit publish | within cargo | 539 s | | 539 s |
| Fleet miss lookup | within cargo | 174 s over 1,092 | 174 s | |
| Broker queue (48 lines, 47 units) | 22,143 to 25,818 | per-unit max summed 1,667 s, max 69 s | overlapping | |
| Memory: growth max 66 s, not enough free memory (6), memory pressure (6) | 1 to 25,048 | | | |
| Failure: `MutationLeaf source authority failed` | 25,838 | | | |
| Failure: compile error in `semio-s-artifact-stdio-xlsx-worksheet-pin` (16 errors) | 26,197 | | | |
| Failure: `Cargo artifact build failed` | 29,693 | | | |

Effective concurrency about 0.93 (summed work 19,707 s / Cargo wall 21,137 s), so this build was effectively serial. The wait component (4,576 s summed) was on memory and broker slots.

## Cargo units: compiled vs reused

Each run has 596 compiler-artifact messages (1,896 for the hub). Every one reports `fresh:false`, so Cargo itself recompiled. Reuse happened only at the cache level.

| Run | Compiled | Restored local | Restored fleet | Total | Notes |
|---|---|---|---|---|---|
| settled-3 | 594 | 1 | 1 | 596 | phase counts match the artifact count |
| settled-5 | 577 | 15 | 4 | 596 | phase counts match the artifact count |
| ingress-main | 502 | 46 | 48 | 596 | phase counts match the artifact count |
| presence-hub | 1,896 | 0 | 0 | 1,896 | no reuse |

Native builds report cumulative totals, not per-run deltas. The last settled-5 summary says 2,713 compiled and 3,806 reused (3,560 local, 94 fleet). The last ingress summary says 965 compiled and 539 reused (535 local, 4 fleet). The last settled-3 summary says 415 compiled and 226 reused (36 local, 190 fleet).

## Top slowest Cargo units

Only the `cargo-timings` lines are derivable. Cargo timings report the top 6 "longest" units per run, and settled-3 adds one more through `slow=` lines. Full top 20 is not derivable from these logs, and the full Cargo log is not present in the folder.

| Run | Rank | Unit | Seconds |
|---|---|---|---|
| settled-5 | 1 | semio-os-history-identity | 282.2 |
| settled-5 | 2 | semio-framework-value-control-physical | 128.5 |
| settled-5 | 3 | semio-ui-scene-camera | 116.7 |
| settled-5 | 4 | semio-os-store-engine-bundle | 98.0 |
| settled-5 | 5 | semio-framework-dsl-record-derive | 88.7 |
| settled-5 | 6 | semio-framework-pack | 84.1 |
| settled-3 | 1 | semio-framework-tool-run-actions | 206.0 |
| settled-3 | 2 | semio-framework-action-bus | 205.0 |
| settled-3 | 3 | tokio | 203.2 |
| settled-3 | 4 | semio-framework-time-travel-actions | 201.3 |
| settled-3 | 5 | semio-os-store-member-open-store | 200.0 |
| settled-3 | 6 | futures-executor | 198.0 |
| settled-3 | 7 | semio-os-store-presence | 187.4 |
| ingress-main | 1 | semio-framework-kernel | 131.8 |
| ingress-main | 2 | semio-framework-pack-json-source-sink | 118.5 |
| ingress-main | 3 | semio-framework-value-native-shared-slots | 118.0 |
| ingress-main | 4 | semio-os-store-replay | 115.8 |
| ingress-main | 5 | semio-framework-manifest-arg-schema | 114.9 |
| ingress-main | 6 | semio-framework-kernel-json | 111.1 |

Hub: no `cargo-timings` line. Its longest units are not derivable.

## Where wall-clock time goes (ranked, across the four runs)

1. **Cargo compile of the describe task** is the largest work block. It was 1,364 s (settled-5), 1,440 s (settled-3), 5,602 s (ingress), and 21,137 s (hub). Compile work is 4,186 s to 26,382 s summed, against a per-unit average of 7 to 53 s.
2. **Unit wait inside Cargo** (memory and broker slots) is 341 s (settled-3), 20,457 s (ingress, 647 waits), and 4,576 s (hub, 119 waits) summed over parallel units. It is queue time and does not add to wall time directly, but it explains the low concurrency in the hub run (effective about 0.93).
3. **Native prototype builds** are long single chains: 730 to 3,052 s for the hub prototype, 1,411 s and 2,151 s for other prototypes in settled-3. The settled-5 builds failed fast (about 1,068 s total).
4. **Unattributed pre-Cargo work** (source reading, overlay copy, provenance) is about 1,040 s in settled-5 (29% of wall), about 3,890 s in settled-3 (39%), and about 440 s in ingress (5%).
5. **Overlay and planning waits** total about 240 s in settled-5 (overlay-copy 89 s, proof 33 s, overlay-space up to 119 s before refusal), 510 s in settled-3, and about 60 s in ingress and hub.
6. **Broker and capacity waits** are large in summed terms (per-unit max summed 1.4k to 3.3k s), mostly overlapping with compile. The largest single wait was 487 s (settled-3), 277 s (settled-5), 154 s (ingress), and 69 s (hub).
7. **Failures**: settled-5 failed on a compile error in `semio-plugin-instance-render` (field `follow_writer_waits` missing on `ToolMachineRuntime`) and then on source overlay space (21.9 GB free against 1.9 GB needed plus 21.5 GB reserved). The hub run spent 5 h 52 min in Cargo before a source authority error and a compile error in `semio-s-artifact-stdio-xlsx-worksheet-pin`. settled-3 was interrupted by SIGINT after 22 min of its final native build.

## Observations

- Source-level Cargo reuse is absent (`fresh:false` everywhere). The only reuse is the cache layer (local and fleet restores), which was 2 to 4% of units in settled-3 and settled-5, and about 16% in ingress.
- Compile cost per unit is roughly 10 s in settled-3 and the hub, about 7 s in settled-5, and about 53 s in ingress. Ingress is the outlier, consistent with heavier memory grants and queueing.
- The hub run's Cargo is effectively serial. Investigate the memory and broker grants for the hub, which requested up to 2,908 MB against a 2,560 MB grant.
