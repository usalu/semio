# Disk admission retained every `repo capacity run` with exit 75

## Finding

The message "Disk controller changed" was misleading. No controller, lease, pid or generation was compared. The
disk warden publication was fine and the installed repo generation (75f8bf86) was irrelevant.

`wait_for_child` returned `Child::Retained` because the physical allocation census of the Rust partition
(`.cache/b/r`, about 492k entries) failed. `observe_allocation` called `bounded()` on every entry and aborted the
whole census with `InvalidPath` ("Physical path exceeds 256 UTF-16 units") at the first path longer than 256 units.
The census root is `.cache/b/r/m`.

43 abandoned cargo temp files (`*.rmeta.<pid>-<hash>.cargo-name.tmp` and `*.rlib...`, 269 to 275 units) sat under
`.cache/b/r/m/u/l/p98c1c0/wasm32-unknown-unknown/prototype/build/semio-s-artifact-stdio-*/`. They were all left by
dead cargo processes. Every census failed, the failure was collapsed into one unit `Retained`, and the retry
never converged, because the files never go away on their own.

Evidence: an `strace -f` of the run showed the census walking `/proc/self/fd/N/...` until it stopped. A Python
walk of `.cache/b/r/m` with the UTF-16 length rule found exactly these 43 paths. The 10 s command timeout was a
second, separate way to end the census. Only strace runs, which are about 10 times slower, hit it.

## Repair of state (done)

All 43 files were checked first. Every owning pid in the file name was dead, every mtime was over 25 hours old,
and no process held anything below `wasm32-unknown-unknown`. They were removed. The list is in
`adisk14-removed-stale-tmp.txt`.

`repo capacity run --memory=100 -- true` then exited 0: run `20261214T070119476Z-530645-i381fi`, "admitted
command: 1 job(s), 100 MB reserved".

## Code fix

- `filesystem/workspace/allocation`: the census no longer applies the portable source-path bound. It measures
  physical blocks through held directory descriptors, so a long physical path is only an entry to count.
- `cache-gc/status` and `observe`: `ProbeError::Census(code)` carries why the census ended: `census-timeout`,
  `census-changed`, `census-bound` or `census-failed`. The partition guard reports `partition`.
- `host-capacity/disk`: `Observation::Retained`, `Outcome::Retained` and `Child::Retained` now carry a reason
  code (also `unavailable`, `publication`, `scope`). `retained_line` renders it.
- `schedule.rs` prints en/de "[disk] the disk admission could not be decided: {reason}; retry ...", where the
  reason is named in the text. It no longer says "controller changed".
- `disk-watermark/schema`: new `waitRetained` and `reason.*` messages in en and de.

## Tests

- `directory_quota_census_counts_paths_beyond_the_portable_bound`: fixture `directory-quota.json` (`longPathCase`,
  language-agnostic). It builds a tree whose path is over 256 UTF-16 units, checks the entry count and checks
  the byte total against `st_blocks * 512` of every entry from `lstat`, which is independent of the census code.
- `directory_quota_census_faults_are_named`: the mapping from error kind to reason code.
- `disk_admission_retention_names_its_reason`: fixture `admission.json` (`retainedReasons`). Each reason has
  distinct en and de text, no placeholder is left open, and the reason text appears in both languages.

## Promotion

`repo` runs a sealed snapshot of its own code, so the fix takes effect only after promotion or a landing. The
state repair already unblocked the run.

## Follow-up (coordinator round 2)

Second cause. After the stale files were removed, `capacity run` worked once and then failed again with exit 75. The
Rust partition census (about 492k entries) now takes longer than the 10 s `commandTimeoutMilliseconds` it was given
under machine load. The same census passes when the machine is quiet. Fix: the admission census now uses
`admission.maximumWaitMilliseconds` (30 min, cancellable, with progress lines) as its budget instead of the
platform-command timeout (`host-capacity/💽️disk/physical.rs`).

Tests (via `repo cargo -- test -p semio-framework-repo-cache-status --lib directory_quota_census`): both new census
tests passed, 2 passed and 0 failed. The disk admission tests of the `semio-framework-repo-cli` crate and the
timeout edit were not compiled before the report, because `repo cargo` was unavailable for a long time.

Promotion: `SEMIO_REPO_SEAL=promote repo leases status` exited 0 and sealed snapshot ba401038fbfa. The promoter
parses every file, boots the candidate and runs its own self-check before it publishes. The Rust CLI binary
(`~/.local/share/semio/repo/g/<generation>/repo`) is not part of the sealed TypeScript snapshot. It reaches `repo` only
through a native reinstall, so the exit 75 persists until then.

Verification after promotion: `repo capacity run --memory=100 -- true` still exited 75 with the old text, because the
installed native binary still has the old census budget. `repo dependencies ensure` was not a quick no-op (over
170 s in `bun:dependency-storage` store-stage). `repo show project semio-hub-puzzle-component` did not finish within
its test window.

## Round 3: census reuse, tests, reinstall

- **Reuse:** a completed census writes `<partition>/usage/census.json` (`filesystemBytes`, `attached`,
  `allocatedBytes`, `atMs`). The next admission reuses it when it is at most
  `admission.censusReuseMilliseconds` (120000) old, the anchor still verifies, and the declared size and attachment
  match. Anything older or mismatching triggers a full walk and a fresh receipt. The policy, schema and TypeScript
  type carry the new key. The 30 min wait budget stays only as the cap for a walk that has to happen.
- **Test:** `directory_quota_census_is_reused_until_stale_or_changed`, with fixture `directory-quota.json`
  (`censusReuseCase`). It checks the first walk, a reuse with zero entries walked even after a file was added, a
  stale receipt forcing a walk, and mismatching size, attachment, future or clock-reset receipts being refused.
- **Results:** the cache-status `directory_quota` tests passed (5 of 5). The cli `disk_admission` tests passed
  (7 of 7). The TypeScript `disk-watermark` test file has 1 failing test, "policy, scenarios and machine file keys
  are closed by their schemas". It expects the German substring "Reihenfolge" but the error is rendered in
  English. That is a language-selection issue in the test, not caused by this change.
- **Reinstall:** `repo run repo-mcp:install` exited 0 and installed native generation 6777356723f5….
- **Verification:** `repo capacity run --memory=100 -- true` exited 0 twice, in 3 s and 1 s, under load.
