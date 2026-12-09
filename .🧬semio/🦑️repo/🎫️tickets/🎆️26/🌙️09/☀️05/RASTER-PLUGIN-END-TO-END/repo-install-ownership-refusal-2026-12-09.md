# Native install refused: ownership and generation state (2026-12-09)

## Symptom

`repo run repo-mcp:install` compiled, then refused "Native installation refuses an executable owned by another installer"; the self-reinstall of `repo cargo` failed with "Managed installation generation required". Every agent was blocked.

## Where the checks live

- `💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs`, `owned_entry`: accepted the public entry only as the launcher symlink, a file with the new frontend digest, or a launcher seed (`launcherSeed` marker in `🧬️schema/🔣️.json`). Nothing else.
- `🧬️generation/🦀️.rs`, `Store::pair` / `Store::stage`: "Managed installation generation required" is the closed-receipt check. `stage` reused an existing generation directory and failed on its unreadable receipt or truncated binary instead of rebuilding it.
- Ownership is recorded only by the records in `~/.local/share/semio/repo` (`current.json`, `dispatch.json`, `dispatch-native.json`, `dispatch-pending.json`) plus the digest of the entry. There is no marker file or xattr.

## What this machine looked like

- `~/.local/bin/repo`: a 63 MB native `repo` of an earlier build (Dec 8 22:40), not a seed, digest differing from the new frontend.
- `~/.local/share/semio/repo` held only `install.lock` and `g/` with one truncated `stage-5420c84dcc4e640b` (Dec 8 15:00, an installer that died). All records and generations were gone since 06:44:22.
- Without a record the entry could not be proven ours, so the native entry was refused as foreign.

## Who removed `g/` and the records

Not established. Checked and ruled out:
- The installer's own retirement keeps every generation a record names and removes only `installed.json` as obsolete record.
- The disk-watermark reclaim (`repo cache gc --reclaim ... --area=unit-cache,cargo-store,source-snapshots`) ended 06:44:19 and touched only workspace caches (log `~/Library/Caches/semio/host-capacity/warden/disk-watermark.reclaim.log`); `g/` changed at 06:44:22. Every root of the disk writer registry is workspace, tmp, store, `~/.l`, `~/.cache/semio/cas` or `~/.semio/cache/wasmtime`; none is or contains the installation store.
- Regression test: `🌡️host-capacity/🧹️disk-recovery/🧪️tests/🟦️.ts`, "no disk writer can select the user installation store" (passes; 8 other tests of that file fail because a peer's registry edit, manual writer `graph-serving-copy`, is invalid).

## Fix

- `🧬️schema/🔣️.json`: `nativeCommand` identity (markers `repo launcher ` and ` (contract `, at most 512 MiB).
- `dispatch`: a physical native command of this repository is adopted and replaced when its record is missing or stale (`owned_entry`, chunked marker scan `carries`). A real foreign executable stays refused with the English / German reason. After staging, the prior activation is read again so a healed generation does not abort with "Original installation activation changed".
- `generation`: `stage` removes an existing generation whose receipt is unreadable or whose binary fails its digest and copies it again.
- `retirement`: leftover `stage-*` directories and files are swept after every install under the installer lock (independent of the process list).
- Tests (dispatch module): adoption without record, adoption with stale record (entry becomes the recorded dispatcher, the new build is active), foreign refusal bilingual, healing of bad receipt, truncated binary and dead staging, four concurrent installers. Also fixed the module's stale `filename(true)` calls so it compiles.

## Result

- Install: `SEMIO_HOST_CAPACITY=off repo run repo-mcp:install` succeeded at 08:33 (the first attempt failed on a peer's unfinished `serde_json` dependency in cache-custody). `~/.local/bin/repo` 66561296 bytes, generation `f64c8c9c...`; `repo --version` runs; `repo cargo --store=shared --configuration=prototype` no longer refuses with the self-reinstall error (it rejects `--version` as an unknown cargo subcommand).
- Promoted: `SEMIO_REPO_SEAL=promote repo fleet status` sealed snapshot 88da427a81d9.
- Open: `an_install_over_an_old_format_running_generation_replaces_it_and_never_deletes_what_runs` fails (legacy `dispatch.json` stays); likely a peer's uncommitted removal of `backend` from the pair format. The stale `stage-5420c84dcc4e640b` goes with the next install.
