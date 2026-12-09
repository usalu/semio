# macOS Blocks Exec From the Tools Image in `.cache` (2026-12-07 ~17:12)

## Symptom
Every new `repo` command fails after 8 s with the machine-state exec probe message: "A program on `<checkout>/.cache/b/t/m/bun/<hash>` did not start within 8 s: macOS blocks programs on disk image volumes mounted inside a protected folder".

## Evidence
- `bun --version` started from `.cache/b/t/m/bun/<hash>/bun` hangs. `sample` shows the main thread in `dyld` → `libSystem_initializer` → `_xpc_collect_images` → `_xpc_bundle_resolve_root` → `_resolve_and_stat_path` → `access()`, blocked in the kernel.
- The same binary copied to `/private/tmp` prints `1.4.2` in 1.5 s.
- Processes exec'd from that image earlier, some of them days old and others about 18 minutes old at 17:31, keep running. The block applies to new execs only.
- The checkout lives in `~/Documents`, a TCC-protected folder, and holds provisioned state in `.cache/b`. So `machineStateDeclareV1` keeps the state in the checkout and does not move it to `~/Library/Caches/semio/state/<hash>`.
- `log show` returns nothing under this account, so the TCC decision itself could not be read. It is most likely a pending or changed privacy decision for programs on image volumes inside Documents.

## Workaround in use
- `SEMIO_MACHINE_STATE_DIRECTORY=$HOME/Library/Caches/semio/state/3f08bbea`, the canonical default for this checkout. With it, `repo capacity run` admits and finishes in 3 s.
- That scheduler is separate (`repo scheduler status` reports idle), so agents keep heavy cargo runs at 2 or fewer by hand.

## Clean fix (needs a decision)
- Move this machine's provisioned state out of `~/Documents` into `~/Library/Caches/semio/state/<hash>`: detach the images under `.cache/b/*/m` once no process uses them, then let `repo` reprovision there.
- Alternatively, grant the terminal or Claude app access to the image volumes in System Settings → Privacy & Security, or move the checkout out of `~/Documents`.
- The tooling should also make the move zero-touch. `machineStateProvisionedV1` currently pins state in a protected folder forever. It should instead migrate the leases and stores, or at least switch automatically when the exec probe reports `hung`, so that one macOS policy change cannot stop every `repo` command on the machine.

## Zero-touch fix (2026-12-07 ~18:20)

### Behaviour
- `machineStateResolveV1(root)` (`🏠️machine-state/🟦️.ts`) replaces `machineStateDeclareV1` in the door (`🚪️door/📜️script.ts`). Pure decision `machineStateChooseV1` (twin `choose` in `🦀️.rs`): a declaration wins; unprotected checkout stays; protected without provisioned state takes the default directory; protected and provisioned takes the default while a fresh marker says so, else probes exec of the tools image: ok stays (drops a stale marker), hung declares `machineStateDefaultDirectoryV1` for this and all children, writes the marker and prints one bilingual notice (`ProbeTexts.switched`), failed stays and fails as before. Existing state is never moved or detached.
- Marker: `~/Library/Caches/semio/state-choice/<hash>.json` `{"choice":"default","checkedMilliseconds":<epoch ms>}`, fresh for 24 h (`Protection.marker` in the schema), so the 8 s probe is paid once a day at most while blocked and the machine returns to the checkout once the block is lifted.

### Tests
- Fixture `🧪️tests/🧫️fixtures/decision.json` (15 decision cases, 9 marker cases); TS (`🛡️protection.test.ts`, incl. end-to-end resolve with injected probe: hung, fresh, stale, ok, failed, declared, unprotected), Rust (`state_choice_decision_vectors`, `state_choice_marker_vectors`), Python oracle `🧪️tests/🐍️protection.py` (run by the TS suite).
- Run with bun directly (36 pass), because `repo` was unusable (below). Rust tests not run: cargo is guarded to the launcher.
- Live probe of the real checkout just now returned ok within 16 ms (the block seems lifted), so no marker was written.

### Blocker for `repo test-file` / verification
- At ~18:07 a peer changed `🚀️launcher/🗂️registry/🔣️.json`; the installed launcher now refuses every command: "runtime registry handoff refused" (with or without the state prefix). The documented rebuild (`📥️install/🐚️.sh`) fails with "Owned bootstrap executable required". Not caused by this change. Unpromoted; `repo capacity run` without the prefix not verifiable yet.
