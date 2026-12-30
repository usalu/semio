# Entry guard: test copies leave the fleet store and the start program's folder alone

29 December 2026. Stage `~/.local/share/semio/test-copies-leave-entry-alone-stage` (14 files, 9 new, no deletes; bases = live). Not landed. Live tree and store untouched.

## Change
- New module `🚦️ready/🏠️own-worktree/`: schema and texts, `🟨️.mjs` (entry folders, entry records, the claim), shared vectors, Python oracle, three test files. The entry asks `readySidecarRefusalV1`.
- Fence (`📦️budget/🚧️fence/`): a test process may not write, rename or delete below the account's entry folder (and an override outside temporary folder and checkout); the store an entry record names counts as the fleet store, also for a checkout without `machine.json`.
- Readiness loop: `createReadyPortsV1` refuses before anything is written; `sidecar ready` (the plain start) ends with one line (en / de) and status 78 before the launcher starts. Rule: the store is one an entry record of this account names, and no such record names this checkout root as its worktree.

## Choice: a missing or unreadable record refuses nothing
A wrong refusal stops a real worker's readiness; a missed one needs a damaged record AND a stray copy. Same for a store no record names (invented stores stay free).

## Shown (scratch mirror, `sandbox-exec`: writes only in scratch, no network, no launchctl; invented homes and stores)
- Live text: 4 cases red (write below the entry folder "done", ports of a copy resolve, the entry asks nothing, its function is missing); the control (own worktree passes) green. The m11 shape: root `…/artifacts/build-contract/p-copy`, a store the record names. A first version of the plain start also ran the real `sidecar ready` in the sandbox: still running on live after 60 s, status 78 on the stage.
- Stage: new tests, live-state, home-roots, lock-hold, native-source, stage-plan: 33 pass, 0 fail.
- **No test starts an entry program now.** `🚀️plain-start.test.ts` proves the step before the launcher: the function the entry calls, and, by reading the entry's text, that the call and the exit stand before the launcher. A real start would need its own sandbox, which macOS refuses inside the fence's kernel confinement (tried: `sandbox_apply: Operation not permitted`); it would have meant exempting the file from that guard.
- `held-stages` (dependencies case, 60 s timeout) and `machine-commands` (listed programs) fail once each in the sandbox, on live's text AND on the stage.
- Merge with `readiness-two-fixes-stage` (only `🚦️ready/🟦️.ts` shared): 0 conflicts; merged text saved below `after-readiness-two-fixes/`. `cargo-discovery-error-2-stage`: no shared file.
- `landing-renews-tools.py`: **renews the tools** (`🚦️ready/🟦️.ts`, `🛰️sidecar/🟦️.ts`).

## Only read, or not covered
- Hub: the running `sidecar ready` processes have `SEMIO_FLEET_ROOT` = the record's worktree. Workers (checked by the coordinator, not by me): 17 machines have record worktree = readiness root; m20 did not answer, m04, m05, m13 not reachable. A worker whose record names another path would get its loop refused (status 78, the line names both paths).
- Guarded: the readiness role only. The agent and other roles started from a copy are not.
- The fence loads under `bun test` only; Rust tests, shell scripts and a product program a test starts keep their rights. A store reached by another mount spelling passes.
- Linux and Windows: paths by vectors only.

## Not run
Types; the hub test; the sidecar's own tests; any repo build. Tests ran with bun directly, not through `repo`.

## Commands (from the ticket folder)
Hub test:

    python3 -I overlay-holds-stage.py test-copies-leave-entry-alone-stage timeout --signal=TERM 2580 nice -n 10 repo stage test ~/.local/share/semio/test-copies-leave-entry-alone-stage --language en -- \
      "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🏠️own-worktree/🧪️tests/🚪️behaviour.test.ts" \
      "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🏠️own-worktree/🧪️tests/🟦️.test.ts" \
      "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🏠️own-worktree/🧪️tests/🚀️plain-start.test.ts" \
      "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🚧️live-state/🟦️.test.ts"

Types:

    node ../FAST-LANDINGS-AND-TESTS/type-check-stage.ts test-copies-leave-entry-alone-stage

After `readiness-two-fixes-stage` has landed (else the base of `🚦️ready/🟦️.ts` is stale):

    python3 -I -c "import os,json,shutil,hashlib;S=os.path.expanduser('~/.local/share/semio/test-copies-leave-entry-alone-stage/');J=json.load(open(S+'stage.json'));p=[x for x in J['bases'] if x.endswith('ready/🟦️.ts')][0];R='/Users/ueli/Documents/semio/';h=hashlib.sha256(open(R+p,'rb').read()).hexdigest();assert h=='552f0dd85831f788c55a4d522ea4692ca78dbb33792eb1bb618cb3481b2dd6fb';shutil.copyfile(S+'after-readiness-two-fixes/'+p,S+'tree/'+p);J['bases'][p]=h;json.dump(J,open(S+'stage.json','w'),ensure_ascii=False,indent=1)"
