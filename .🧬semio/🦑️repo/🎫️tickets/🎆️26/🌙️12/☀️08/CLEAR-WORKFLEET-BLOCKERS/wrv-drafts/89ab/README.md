# 89a/89b drafts taken out of the live tree (WRV, 15 Dec)

Insert-only patches of exactly my lines, reversed with `patch -R`. Re-apply after LANDED, one file at a time (re-read first), from `R=.../🤝️shared-worktree/🔁️replica`:

    patch -p0 "$R/<file>" < <name>.patch

| patch | file |
|---|---|
| lineage-rs | ⚙️engine/🧬️lineage/🦀️.rs (admit_chain, Verdict incl. Echo, CHAIN, unit test) |
| clash-ts | ⚖️clash/🟦️.ts (admitV1 and types) |
| clash-schema | ⚖️clash/🧬️schema/🔣️.json (Admission* defs, Fixture.admission) |
| clash-fixture | ⚖️clash/🧪️tests/🧫️fixtures/🔣️.json (`admission`: 19 vectors incl. 4 replays) |
| clash-test | ⚖️clash/🧪️tests/🟦️.ts (admission test) |
| admission.ts | new file ⚖️clash/🧪️tests/🤝️admission.ts |
| clash-oracle | ⚖️clash/🧪️tests/🐍️.py (admission mode; stays in the live tree, harmless) |

Then: `repo cargo ... test -p semio-framework-replica-engine` (journal crate of lineage), clash TS tests, oracle `admission` (ok 19).

Note (run before the echo change, load 147): admission.ts vectors test passed; the oracle test got exitCode null after 127 s, i.e. the spawned Python was killed by the 120 s test timeout under load, not a logic failure (the oracle run directly printed ok 19). Rerun after LANDED at normal load.
