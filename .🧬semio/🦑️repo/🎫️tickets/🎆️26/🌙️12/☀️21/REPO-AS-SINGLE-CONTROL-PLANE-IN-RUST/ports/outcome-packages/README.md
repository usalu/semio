# 🚥️ Outcome packages: one contract for every message and exit

State 23 Dec 2026, 11:55, cut against live after `live-group` (11:30). **Ready to apply:** all 149 changed crates with tests have run; the nine tests that stay red and why: `build.md`. The whole order was applied to copies of the live files at 11:45, with `step.py` for the last part, and gave the tested copy byte for byte.

| Patch | When | State |
|---|---|---|
| `live/replica-repair-row.patch` | applied by the coordinator at 10:19 | the missing row of `repo replica repair` |
| `live/command-tree-rows-test.patch` | now, on live; at the latest before turn 10 | fits live; not compiled, its rule checked by script: finds `replica repair` when the row is missing, nothing today |
| `live/os-test-deadlock.patch` | now, on live; at the latest before P12 | a test of `repo-command-os` locks one mutex twice and hangs for ever, on live too; one line, the repaired test passes in the copy |
| `P0-foundation.patch` | right after turn 8 and `repair-8` | fits, compiled with everything after it |
| P9, P10, P11, P12, P13, P14, P14b, P15, `law.patch` | after turn 20 and `repair-20`, one step: `python3 -I step.py check`, then `apply --apply` | 1,218 files; fits, compiled, tested |
| `P14-gate.patch` | after that, together with the rebuilt Windows program: `step.py gate-check`, `gate-apply --apply` | fits; the Windows program is not built |
| `docstrings-repo.patch`, `docstrings-other.patch` | after turn 15 | fit live; the first also fits after all packages; not compiled |

Four repairs on top of all this, not compiled yet: `after/README.md`.

The valid turns with their repairs: `turns/README.md`. `P0-test-repairs.patch` is gone: one of its four files is live, P9, P13 and P14 carry the other three.

**Places left:** 61, each named with a reason in both languages in `🚥️outcome/🧪️tests/📋️exceptions.json`. The Python oracle passes on them (1,967 sentences, 467 cases). A new place, a vanished exception or a missing reason fails it. The five places of the gate stand in `law.patch` and leave with `P14-gate.patch`.

**After each later change of live:** the patches must be cut again if it touches their files; `step.py check` says so and writes nothing.

Files here: `plan.md` (order and conditions), `guide.md` (the contract for converters), `build.md` (what was compiled and tested), `readers.md` (proof that no program reads a translated text), `P9.md` to `P15.md` and `P14b.md` (per package), `plain-text.md` (the 142 places with one language as plain text), `merge-2026-12-23.md` (an earlier merge), `save/changes-chain.tgz` (safety copy of all changed files, removed at the end).
