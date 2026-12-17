# Repo install failures on fleet workers

## Findings
- "The repo install failed (exit status: N)" is `FAILED` of the self-reinstall flight (`⌨️command/🛂️admission/🔁️reinstall/🦀️.rs`, `install_with_recapture`). The flight holder runs `repo run repo-mcp:install` as a child and treated every non-zero status as a hard failure, recorded it in `reinstall-last.json` and backed off 900 s on an unchanged snapshot.
- Exit 75 is EX_TEMPFAIL, not a compile error. Producers in the child: preemption to break a memory hold-and-wait (`preemptedExit`, `🌡️host-capacity/⌨️command`), a cargo wrapper that waited too long for admission, a graph memory refusal, and the sealed-snapshot refusal ("none could be promoted ... nothing ran (exit 75)"). All say "run again". On a 16 GB mini the install competes with the other stages for the grant, so preemption is routine.
- Exit 143 is a SIGTERM/SIGKILL of the install tree (`carried_status`: any signal maps to 143), most likely the memory or disk warden (g1-m16 had 3.7 GB free) since the caller did not cancel.
- The 40 repeated failures: every stage retry re-entered the flight, which counted each transient end as a failure.
- Local reproduction here: `repo run repo-mcp:install` never reached cargo; it looped in "Promoted the sealed snapshot ... 70-78 s" because concurrent edits on the live-replicated tree keep invalidating the ~4000-file promotion. Workers fed by the replica daemon are exposed to the same churn.
- Mesh logs were unreachable from this machine: `repo fleet mesh call g1-m12 ...` fails with "No ED25519 host key is known for semio-mesh-g1-m12" (strict host key checking). The compile errors of g1-m03/g1-m19 were not reproducible here without a finished install.
- `installFloorMegabytes` is declared in the host-capacity schema but unset in `🔣️policy.json`, so the install gets no floor.

## Fix
`transient_pause` in the reinstall flight: an install child ending with `tempfailExitCode` (75), or `terminatedExitCode` (143, also a signal death) while the caller did not cancel, is run again by the holder after a pause doubling from 30 s to 300 s, at most 5 times; only then it is a failure. Cancellation still ends at once. New keys in `🧬️schema/🔁️reinstall.json`, language-agnostic vector `transientCases` in `🧪️tests/🔁️reinstall/🔣️.json`, checked by the TS test of the installation module and a Rust unit test.

## Open
- Not compiled or run here (promotion churn); run `repo test` on the reinstall module once the tree is quiet.
- Consider setting `hostCapacity.estimates.installFloorMegabytes` after reading a worker's capacity ledger (needs mesh access).
- The stale-binary-contract health row clears once one install succeeds.
