# Sourcing Stall: Old Evidence, Held Cut and Live Source

## Decision and boundary

The held `92a2957bd7fe` component cannot pass the current-ingress gate while the live ingress differs. A successfully built held component may later support a separately identified historical diagnostic, but it cannot establish the current fix or replace current-source browser acceptance. A newer managed source generation would be necessary if the live bytes remain as sampled. Do not change the active build or relax the gate on the basis of this audit. No browser, build or source change was performed.

## Historical observation

The captured `🗑️generated/minimum-availability-undo-only/minimum-availability-curation-prefix.json` shows English boot, add KVH, increment 1→2→3 and undo to 2 passing. Minimum 25 leaves two rows; clearing to 0 failed with 2 instead of 12. Its `console-en.txt` records `plugin.command-stalled`, command 279, instance 1, 16,384 quiet turns. The probe reloads after the wedge. The separate count-only receipt passed the same set and clear without undo; it is an association, not causation. The historical note attributes that run to the old generation. An old instance's `🧾️sources.json` records ingress digest `519422001c014655e067492514fc59aa33effd739b02d8f7cbe8447692967efd`; the current canonical old Sourcing sources receipt records the same digest. This is corroborating retained source evidence, not an independently proven temporal binding between this historical browser and those precise files. Old source bytes with that digest were not found in the inspected managed checkouts, so an exact textual old→held diff cannot be claimed.

## Held and live observations

Fresh independent SHA-256 reads of `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs` returned:

| Source | SHA-256 |
| --- | --- |
| Old retained source receipt | `519422001c014655e067492514fc59aa33effd739b02d8f7cbe8447692967efd` |
| Held cut | `3fc9b124d5c20305563e78d58c4303f7660884df08683f2c0db5522e4a337a4b` |
| Live sample | `f0f18862bc6bcc6c23d5445e7959b0d8b94ae0c2fb8f946cb74480bceb8d1ae0` |

These are different identities; a hash does not itself specify the old text delta. The previously retained but not proven browser-source snapshot `68f06b23cfd8` hashes to `aa1a05cd370677e2c09e1380cadfc9bd40c5fcc7bd3724ca194d49cf632f34a9`. Comparing that snapshot's actual file with held shows held introduced `CommandTurnLedger` accounting for paid exchange work and draining failed command sources under the failed command's grant. This is a true comparison of those two snapshots, not a reconstruction of old browser bytes. In particular, changing stall accounting can change whether a fault appears without proving the waiting command completes.

The actual held→live diff adds an eight-turn counter for a retained generic command, resets it when that command finishes, and exposes `retained_command_waits_for_maintenance`. The live `⚛️reactor/🔄️turn/🪜️entry-lifecycle-and-retirement/🦀️.rs` uses that signal and `plugin_live_cleanup_has_work` to repeat live cleanup while work remains; the latter function is also new in live `⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs`. Live `🪜️maintenance-ladder/🦀️.rs` additionally recognizes returned snapshot read pressure. All three of these changes are absent from this cut. Conversely, `🧵️instance/📄️docs/🦠️envelope/📥️staging/🚪️ingress/🦀️.rs`, which loops retirement of returned snapshot reads under the available grant, is byte-identical between held and live (`d6c96865f879f0f8ce2ae089cb03d4f11fcb8d1cdf594fe77799df74f7ccc578`).

The independent FEM investigation at `../../../../🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/browser-command-stall-2026-12-06.md` observed a real browser maintenance-pump backlog and describes these shared changes, but did not isolate the waited capacity and explicitly requires a new Wasm browser replay. Its native fixtures call maintenance directly and are not an equivalent end-to-end pump test. That separate observation makes the held→live changes credible candidates, not an established explanation of this Sourcing incident.

The Sourcing `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📉️set-filter-min-availability/🦀️.rs` is identical between held and live (SHA-256 `472a7836b1be1a5f632262c0dfc8e58726c4555ae93e1847214f528830665110`). Its handler computes the clamped value from `delta` or `value` and emits a config mutation; it does not itself explain the postdecode exchange's quiet state. Current and held also share the native undo/minimum test source `✏️editor/🧪️tests/🧬️app/🦀️.rs`: two laws exercise undo or undo/redo followed by minimum set, clear and sort with the fixture. The earlier recorded native run passed both; it does not simulate the browser's real command-ingress pump and does not settle this regression.

## Narrow replay after current artifact proof

Capture a new, empty attempt directory and run the already retained `🗑️generated/minimum-availability-undo-only/probe.ts` in English using the verified new Sourcing lease and artifact, via the pattern in `minimum-availability-reproduction-comparison.md`. It checks add, count, undo, minimum 25 and clear 0, capturing console and checkpoints. Retain the console even if the script reloads. A repeat of clear failure plus the exact fault is a matching symptom; successful final 12 rows and no stall prove only this bounded run. A timeout without the fault is inconclusive, particularly because stall accounting changed. Compare with the count-only control if needed. If a repeat remains, a bounded stage/owner/grant and maintenance-frontier witness at the real quiet exchange return is needed before assigning a root cause. Run the normal bilingual acceptance separately.
