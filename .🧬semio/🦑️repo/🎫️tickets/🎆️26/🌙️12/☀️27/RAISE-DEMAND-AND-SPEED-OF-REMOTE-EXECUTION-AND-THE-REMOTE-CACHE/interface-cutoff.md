# 🔭️ Why unchanged crates get new keys (27 December)

## What is meant to happen

`unit-cache/🔭️interface` identifies a library by what its dependants can observe. After an edit inside a function body the dependants stay cache hits; their recorded crate hashes are replaced. Today this is only used by dependants that emit metadata alone (`check`), `📜️core.ts:292`.

## Why it does not happen

`📐️canon` (7 December) adds `-C lto=off` to units that only build an rlib, without optimisation or with one codegen unit. The interface rule refuses every command line that names `lto`, also "off". Such a unit gets no identity; its dependants count its bytes.

| Check | Result |
|---|---|
| Probe on g1-m02 (`cutoff-probe.test.ts`) | no identity file with an identity after any round |
| `cutoff` on g1-m02 with only "lto" taken out of the list in memory (`cutoff-proof.test.ts`) | 5 of 5 green |
| Live test | red, 4 of 5 |

Since 7 December at the latest these units had no interface identity.

## The safety net is missing

The policy describes a canary: one restore in 32 is compiled again, and a difference switches the mechanism off. Its functions are called only by tests (found by lean-builds in the repo library; Rust was not searched).

## Stage on hold: `interface-lto-off-HOLD-stage`

3 files. An explicit `lto=off` counts as no LTO; `fat`, `thin`, an empty `lto` and a later `lto=fat` are still refused. The eligibility test is green, red without the change. It must not land before the canary works, because it switches the mechanism on for the fleet.

## Proposed order

1. A working canary.
2. The repair, for `check` units.
3. Units that produce code, only if the figures of lean-builds justify it. There the hash also sits in the `.rlib`, debug information carries line numbers, and shared generic code can sit in either crate.

The main session reads the design before anything goes live.

## Figures of lean-builds (`unit-cutoff.md` in its ticket folder)

| | `check` | code units |
|---|---|---|
| Results since midnight | 5,575 | 45,471 |
| Same size as an earlier version, other digest | 2,310 | 26,061 |
| Rebuilt only because of dependencies, with a recorded time | 4 | 1,087 builds, 0.28 h |

For code 4 to 20 % of the compile seconds that were recorded, on a basis of 1.4 h. For `check` the basis is too small for any statement. Common view: code units only after a better time basis.

## Output contract versions

Three versions appear in today's data: 4 was already committed on 23 December at 23:15, 5 came with 5a8 on 27 December at 10:51, and g1-m12 still writes 3 (521 results between 11:53 and 11:59), so it is at least three and a half days behind. m07, m15, m21 and m22 wrote 4 for about an hour after 5a8. Each new version makes all earlier units useless for the fleet. Such changes should be collected into one landing.

Settled by lean-builds later: exports differ in 23 of 303 pairs. g1-m12 is stuck on version 3 (reported to worker-readiness); m07, m15, m21 and m22 were still on 4 around noon. Mixed versions cost at most 150 s of 936 s of recorded compile time.

Open, for remote-cache-exec: 1,348 results of version 5 were built twice by two machines that both had version 5. Not examined: whether the claim of the server was missing, expired or not asked for.

## Is it worth it? (lean-builds, events of the hub, 25 Dec 23:26 to 27 Dec 11:17, about 868,000 s)

| Rebuilt only because of dependencies | Upper bound | Likely |
|---|---|---|
| `check` (the repair alone) | 14,875 s, 1.7 % | about 10,400 s |
| Code libraries (needs the extension) | 5,074 s, 0.6 % | about 1,300 s |

For 58 % of the time kind and slot are not known, so the true shares can be higher. On the workers only 7 % of the results are `check`, on the hub 56 %.

Conclusion of both sessions: no extension to code units. Canary and repair for `check` are a small gain, mostly on the hub; low priority.

Double builds: of 2,101 keys stored by two machines, 1,221 pairs span a loss of the index. So part of them probably comes from the lost index and not from a missing claim; not proven.
