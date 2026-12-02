ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H381/stage (gate check pending (train); no dependency on another stage; touches only the build sealed module, the door script, the build guide)

# Result H381: sealed repo-tool release

## Finding
The sealed door machinery (build/sealed: trampoline, promoter, store) was live but off: defaultMode live, store empty. A real promotion on live (SEMIO_REPO_SEAL=promote) works: 2745 files, 38 MB, 95-130 s under load 50, repeated because the tree moved. The `repo tool promote` equivalent is SEMIO_REPO_SEAL=promote. --tool=live is taken (nx|bazel|semio), so the flag is --seal=<mode>.

## Stage (14 base files + 2 new)
- defaultMode sealed; --seal=live|sealed|promote (any position before bare --), env stays.
- Release follows a quiet tree: drifted + newest change older than promotion.settleMilliseconds (90 s) -> detached promotion, command runs the current release.
- Bootstrap: no release -> first command runs live, detached promotion once per 2 min.
- Promotion gate adds check.smoke (repo land status, repo fleet status --json) from the candidate's own copy, and refuses a candidate whose checks add an entry to a closure directory (guard.outputs excepted).
- Rollback: release that does not start -> door+kernels rolled to previous, command restarts once, digest on faulty.json, not promoted again until the tree changes.
- Tests: flag table vs Python oracle, refresh model vs SQL, state-write unit + real-process cases, smoke failure, rollback/bootstrap/refresh with real processes, broken live edit leaves released tool working. README/build guide en+de.

## Proof (repo land check, clone overlay, slot wrapper)
typecheck passed, suite-law passed, dangling-imports/limits/debug-lines passed; sealed store, trampoline, mode, interleavings tests passed. Only red: four test files stopped waiting 120 s for a capacity grant (door, build workspace laws, sealed processes, sealed closure; load 52-54, infrastructure, not assertions). Those four were not run to completion; the first check ran closure/processes green earlier.

## Open items / limits
- No runtime fs write guard: Bun binds named node:fs imports before any patch; enforcement is the before/after closure-directory comparison in the gate.
- Go launcher passthrough of --seal= not verified.
- Smoke suite is two light commands (test-file/typecheck dry runs take 6 min under load).
- Sidecar roles / replica launcher sealing (H94 patches) not included.
- Flip makes new checkouts run live until a first release exists; first promotion takes ~2 min.
