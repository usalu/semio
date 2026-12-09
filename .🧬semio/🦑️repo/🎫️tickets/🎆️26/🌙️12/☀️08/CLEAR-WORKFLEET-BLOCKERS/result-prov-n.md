# Lane prov-n: m05 missing directories, m19 rustup without default

## Evidence (both workers share one cause)

Both workers ran the `native` stage on a checkout that the replica had not yet materialised.

| Worker | `attest.json` `queue.incoming` | `latency.applyMs.samples` | What the stage saw |
|---|---|---|---|
| g1-m19 (new macOS) | 57 654 | n/a | `view.txt` lists ` D rust-toolchain.toml` and 18 645 more missing files |
| g1-m05 (Windows) | 72 812 | 0 | `view.txt` lists 31 758 missing files; `durable-group/🚢️commit` is not on disk |

- The `durable-group/🚢️commit` files are in the store. They were published by g1-m16 (segment 5, hlc 1796702897734, about 04:08Z) and g1-m17 (segment 25), and the server's index links are in segment 309. m05's cursors are already past them, so they are read and queued, not applied. There is no path-normalisation or conflict loss here: `conflicts.json` has 166 entries and none touches this tree, `guards.normalisationInsensitive=false`, and a scan of all 366 813 store events (`🗑️generated/prov-n/scan.ts`) found 0 events that fail the closed event check.
- The ENOENT on m05 matches the `source-transient` pattern, so the stage retries after the tree changes. It is a symptom of the backlog, not a defect of the stage.
- m19's `rustup toolchain install --no-self-update` had nothing to resolve: no `rust-toolchain.toml` on disk, and no rustup default on a fresh machine. Hence "rustup could not choose a version of rustup to run".
- m05 additionally reports `pending` replica code `e1d64e7e…` refused by its self-check: `the daemon does not boot: Closed fleet event required: … must match exactly one oneOf branch`. The offending event sits in m05's local state (`.cache\f`, not on the store), so it could not be identified from here. The error did not name the event. It does now (see below), so the next self-check names it.

## Fixes

1. Readiness waits for the replica (root cause for both): `🚦️ready/🟦️.ts`, `🚦️ready/🧬️schema/🔣️.json`.
   - New `readyReplicaBacklogV1` reads this origin's fresh `attest.json` (`sync` true, younger than `replicaAttestationFreshMilliseconds`). A backlog of `replicaBacklogEvents` (2000) or more makes `readyDecideV1` answer `wait` with the new code `replica-catching-up` (en/de text, shown with the event count). It sits next to `plan-busy`. A stage in flight is never interrupted, and a stale, missing or non-syncing attestation never blocks.
   - Port `replicaBacklog` in `createReadyPortsV1`.
2. Pinned toolchain, zero-touch, no rustup default needed:
   - `🥾️bootstrap/🐚️.sh`: new `rust_toolchain_install_arguments` derives `toolchain install <channel> --profile … -c … -t … --no-self-update` from `rust-toolchain.toml`. `install_rustup_toolchain_with_receipt` runs `rustup "${install[@]}"`. A missing or channel-less file now fails with `ENOENT: no such file or directory, stat '<root>/rust-toolchain.toml'`, a line the readiness retry classifies as `source-transient`.
   - `🥾️bootstrap/🔵️.ps1` (`Get-RustToolchainInstallArguments`) and `🦀️rustup/🔷️.cs` (`install` argument, validated by a closed pattern): same on Windows.
3. Diagnosability of the m05 self-check: `📒️journal/🟦️.ts` `describeEventV1`; `requireEventV1` now names hlc, operation, path and field names.

## Tests added or changed

- `🥾️bootstrap/🧪️tests/🧰️toolchain/🟦️.ts`: expected arguments now come from the real `rust-toolchain.toml` parsed by `Bun.TOML` (third-party oracle), replacing the fixed `rustupToolchainArguments` row in `🔣️.json`. New: pinned arguments; missing file waits and matches `readySourceTransientV1`; Windows source checks.
- `🚦️ready/🧪️tests/🟦️.ts`: backlog holds a stage (worker world and decision table), backlog threshold, freshness, `sync`, malformed input.
- `📒️journal/🧪️tests/💾️store.ts`: refusal names the event.

## Verification

- Shell helper run by hand against the real repo: prints the 15 expected arguments (`toolchain install nightly-2026-07-20 --profile minimal -c rust-src -c llvm-tools-preview -c clippy -t wasm32-unknown-unknown -t wasm32-wasip2 --no-self-update`); in an empty dir exits 1 with the ENOENT line.
- `SEMIO_LANGUAGE=en repo test-file <file>`: see the section "Test runs" below.

## Not done

- m05's offending local event (needs the m05 `.cache\f` state; with the new message the next `repo replica self-check` names it).
- The Windows `.ps1`/`.cs` paths were not run (no PowerShell on this host).

## Test runs

All via `SEMIO_LANGUAGE=en repo test-file <file>`:
- `🥾️bootstrap/🧪️tests/🧰️toolchain/🟦️.ts`: 47 pass, 14 skip (Windows-only), 0 fail.
- `🚦️ready/🧪️tests/🟦️.ts`: 65 pass, 0 fail.
- `📒️journal/🧪️tests/💾️store.ts`: 18 pass, 0 fail.
