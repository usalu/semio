# Mesh host keys on g1-server

## Symptom
`repo fleet mesh call <origin> <verb>` failed with "No ED25519 host key is known for semio-mesh-<origin>" (status 255). `fleet mesh reach` showed most peers unprobed.

## Cause
- Mesh directory of the account: `~/Library/Application Support/semio/fleet/mesh`. `known_hosts` and `authorized_keys` there were both 0 bytes.
- The signed roster in `/Users/Shared/semio-store/v1/fleet/mesh/roster` was healthy: 19 rows, every peer publishes `hostKeys`, 17 of them admitted by signature. Current source (`meshKnownHostsV1`) derives 17 lines from it, so the derivation (`semio-mesh-<origin>` alias, `HostKeyAlias`, strict checking, path) is correct.
- The writer was the `fleet-mesh` sidecar (pid 98428, started 19:09), which kept running mesh and healer code loaded before the edits of 19:14. Its `mesh.json` carried no `diagnosis` field and `accepted 0 / known 0`, and it rewrote the files empty each round. It was never replaced because `sidecarEntryHashV1` hashed only the sidecar entry file (healer `.mjs`), not the modules it imports (mesh `.mjs`, schema), so a daemon handover adopted the stale sidecar.
- Separately g1-server's own roster entry was unsigned (identity key present but old sidecar did not sign), so peers could not admit g1-server either.

## Fix
- `sidecars/🟦️.ts`: `sidecarEntryHashV1` now hashes the entry plus the transitive closure of relative imports (static, `export from`, dynamic `import()`, JSON). Any edit of an imported module retires the running sidecar at the next adoption. Test added in `sidecars/🧪️tests/🟦️.ts`.
- Applied locally: one provision round from source (`mesh.mjs provision`) wrote 18 known_hosts and 18 authorized_keys lines and signed the own entry; the stale sidecar was then terminated and the supervisor restarted it with current code (mesh.json: accepted 18, known 18, diagnosis []). known_hosts persisted across rounds.

## Results
`repo fleet mesh call g1-m15 status` works. `repo fleet mesh probe`: 11 of 16 reachable (m01 m02 m03 m05 m07 m08 m12 m13 m15 m17 m20). Failing: m04, m06 (unsigned entry), m10, m14, m18 (peer side, not host keys). m09, m11, m16, m19 skipped (never enrolled, parked, not in roster).

## unit-cache collect failure
The worker runs `reclaimUnitStorageNativeV1` -> `repo cache gc --area=cargo-unit-hashes --store=<.cache/b/r/u> --capacity=<volume> --bytes --reclaim=<n>` and the real cause was thrown away: stderr lines went to an absent `write`, the error carried only the exit code.
- Hypothesis "installed repo refuses --capacity" is not confirmed: the Rust parser ignores unknown flags and ignores `--capacity` without error, and the same Dec 6 launcher on g1-server accepts the exact command (dry run, exit 0). The worker's `stale-binary-contract` row (installed repo older than the checkout's Cargo contract, since Dec 6) is real but concerns Cargo ingress.
- A fresh `fleet collect g1-m15 --what=unit-cache` was not answered within 420 s, so the actual error is still unread.
- Change: `collectNativeOnceV1` and `collectNativeCargoV1` (`unit-cache/gc/native/🟦️.ts`) now append the last output lines to the error; test added in `single-flight/🧪️tests/🟦️.ts`. The next worker failure names its cause in the collect result.
