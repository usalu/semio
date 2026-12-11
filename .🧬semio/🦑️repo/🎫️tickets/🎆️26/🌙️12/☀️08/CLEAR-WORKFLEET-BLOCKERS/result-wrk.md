# Lane WRK (12/11 Midday): worker readiness faults

## Done
1. g1-m10 EACCES lstat `◻️2d/.../Cargo.toml` (repo-mcp, snapshot walk). Not reproducible from here: the dir is 0755 on the server, no replica code chmods directories (only materialise toggles u+w on files), and the race table only treats EACCES as a race on win32. Cause on the worker is unknown (a parent dir without search permission or macOS consent) and cannot be read from the logs. Readiness fix: `EACCES: permission denied, <syscall> '{root}...'` is now a `sourceTransientPatterns` entry, so such a fault retries when the replicated tree changes (or after the back-off) instead of staying a plain `stage-failed`; the test cases are added in `🧱️source-transient/🟦️.ts`.
2. g1-m14 "registry handoff refused" (native). Real bug. The bootstrap (`🐚️.sh` and `🔵️.ps1`) reuses an installed command after `--help` plus the digest receipt, but the launcher refuses every bound verb when its baked registry authority differs from the checkout's. The reused command therefore failed `dependencies ensure` forever (44 attempts). The verifier (`verification/🟨️.mjs`) now exports `registryHandoffRefusedV1`: it sends the same `--semio-repo-registry-handoff={root,sha256}` the frontend sends and checks the refusal text. Its CLI prints an empty path (cold setup, so the seed is rebuilt from the checkout) when refused. Both shells use that CLI, so no shell edit was needed. Run against this host's command: not refused, and it prints the path.
3. g1-m03 "Repository tool dispatch exited with 1". The probe `repo tools exec --light bun -- -e ...` works on this host (printed the challenge, exit 0). On m03 the frontend printed its usage text, so the installed frontend rejected an argument. This is consistent with a stale frontend or a lagging checkout, as the replica-catching-up refusal says. The error hid the cause (stderr was dropped). `probeNativeRepoToolDispatchV1` now appends the first stderr line to the error message, so the next failure names it.
4. g1-m06/m17 `launcher/🚪️shims/🟨️.mjs`. The file exists here (2739 B, Dec 10). It is replica lag: m17's attestation shows backlog and `replica-catching-up` already waits; m06's fault is classified `source-transient` (its record is silent since 09:03). The `Cannot find module '{root}...'` pattern already covers it. Installer-side tolerance was not added: the readiness gate (`readyReplicaBacklogV1`, 2000 events, 180 s freshness) is the intended hold. Gap noted: a stale attestation or a backlog under 2000 events lets a stage run on an incomplete tree.

## Verified by
- `repo test-file .../🧱️source-transient/🟦️.ts`: 4 pass, 0 fail (python oracle included).
- `node verification/🟨️.mjs` on this host: prints the dispatcher path, exit 0; `registryHandoffRefusedV1` import resolves.
- Written, NOT run: the new refusal branch against a genuinely stale launcher, and the stderr suffix in the dispatch probe (whole-repo typecheck was started by mistake and auto-backgrounded; trivial `string` use of `result.stderr`, type `OwnedCommandCaptureV1`).

## Not done
- Root cause of m10 EACCES; needs a look on the worker (`ls -ld` on the path ancestors).
- Replica gate for stale attestation (see 4).
- Rust launcher/handoff files untouched.

## Install
Native repo binary: no. Bootstrap/verifier (.mjs/.sh) and the ready sidecar schema ride the replicated tree; the sidecar reads the schema at its next restart.
