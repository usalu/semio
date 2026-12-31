# ✋️ Held texts: written down, nothing built or landed

## For the native list: a run booked without being asked counts at what it holds after 30 s
One piece; all five parts together or none. Today it is 10 minutes, so too much is booked, never too little.
1. `📏️decision/🟦️.ts`, type `HostIdlePolicyV1`: add `adoptedAfterMilliseconds?:number`.
2. Same file, `idleHostMegabytesV1`: `const after=grant.operation==="unadmitted-run"?rules.adoptedAfterMilliseconds??rules.afterMilliseconds:rules.afterMilliseconds;`
3. `📏️decision/💳️charge/🦀️.rs`: the same line with `rules.optional("adoptedAfterMilliseconds")`.
4. `🧬️schema/🔣️.json`: the field (native input, therefore held).
5. `🏗️build/🔣️policy.json`: `memory.idle.adoptedAfterMilliseconds` = 30000 (native input as well).
Still to be written: a check of the value where the decision reads the policy. Sources: copies at `~/.local/share/semio/for-worker-readiness-adopted-rule/` (change-sets), sha256 bb3b58ea…, f756101e…, 877d9aff…, d1bea660…; take only these lines, the files are older than live. The test is on live already (`🎈️unadmitted-charge`), its first two parts are red until then.

## For the sync's folder: a sealed copy that somebody runs from is not removed
- Fault: the native sync keeps the newest four copies in `.cache/f/k` and the one its own binary started from (`🏃️daemon/🛟️supervise/🦀️.rs`, `share_code` → `prune_keeping(root, keep, &[started])`). The relay runs from such a copy and loses it under itself; seen on 30 December as `ENOENT … .cache/f/k/72f8c4710aa2` in its log.
- The marks are there already: whoever starts from a copy writes `.cache/f/k/use/<key>-<pid>.json` with pid and time. The TypeScript side reads them (`🛡️resilience/🟦️.ts`: `codeSnapshotUsedV1`, `pruneCodeSnapshotsV1`), the Rust side does not.
- Cure: `prune_keeping` in `🔁️replica/🛟️supervisor/🔏️code/🦀️.rs` leaves out every copy with a mark whose process lives and did not start after the mark; what cannot be read counts as in use. Same rule and same cases as `codeUseHoldsV1`, vectors shared. Native, so with a release.
- Seen beside it: a mark is only removed when its copy is looked at again; 45 marks lie there.
