ready to land (typecheck by the train gate; FB5d rebased onto LB1e command tree and queued after LB1e; precheck OK for all four, at the queue head): /Users/ueli/semio-wave-sp/1208/FB5/a, b, c (after b), d (queued FB5a FB5b FB5c FB5d)

# FB5 result (12/08): graph service and promotion robustness

## (c) FB5a: "Import refused, replica settled" exits 75
- Schema `📣️progress/🧬️schema` TypedRefusals: `import-closure` exit 1 -> 75 (EX_TEMPFAIL, live-tree churn a retry cures). Test in `🏷️typed-refusals`: both languages exit 75, and only that class has 75.
- Red: 1 fail (`received 1`), green: 21 pass (direct bun in the stage overlay).

## (a) FB5b: crash loop fails fast
- Cause of the spin: a launchd-restarted service that crashes the same way every time keeps its start handle alive, so a waiting client waited out `startCeilingMilliseconds` (1 h) per request.
- `🧾️exit-log` `crashLoopOfV1`: the newest `crash` rows with the same first error line (starts ignored, any other exit or other error breaks the run), count >= `HostPolicy.crashLoopMaximum` (3), newest at or after the client's start. `connectHostV1` throws the typed refusal `crash-loop` (retry never, en/de text `host-crash-loop` with count and error) instead of waiting.
- Red: the start-identity test times out at 120 s (the spin); exit-log test fails on the missing export. Green: exit-log 6 pass (incl. 120-round string-regex oracle), start-identity 8 pass, protocol 23 pass.

## (b) FB5c: canary before promotion
- The sealed promotion already runs the declared self-check commands of a candidate (`check.commands`), but they were light commands (`leases status`, `capacity status`): a snapshot that loads yet whose graph service cannot start was promoted (the three host-wide outages).
- New `repo service host check` (`⌨️command/🌐️host/🐤️canary`): loads the modules the service command imports, boots the real `runHostForegroundV1` on a throwaway runtime (private socket dir, random identity, scratch root), asks for status, stops it, deletes the directory. Failure: exit 1, stderr names the error with its stack (so the module). Added to `check.commands` in the sealed policy; the promotion (explicit `SEMIO_REPO_SEAL=promote` and automatic) refuses, names `repo service host check` and the module, and the previous seal stays current (existing `blocked` path).
- Red: fixture candidate whose only fault is the service start was `promoted`; green: `blocked`, pointer digest unchanged, then promoted again after the fix (store suite 18 pass). Canary tests 5 pass including the real composition (3 s). The canary caught a wrong import path of its own first draft.
- Not run end to end: `repo service host check` through the sealed door (the sealed snapshot is the old tool; the door printed the old usage). It first runs after landing and promoting.

## Sealed tool drift (coordinator message): FB5d, option 1
- Choice: automatic promotion after a landing that applied a file of a sealed snapshot. Option 2 (the seal carries the data) already holds for statically imported data; the failure was code validating LIVE-read data against sealed schema, so a seal cannot cure live reads, and the AP5 law already routes those to the live reader. Promotion after the landing closes the whole class (code, policy, schema) with one rule, and the FB5c canary keeps a bad tool from being sealed.
- `🚉️land/⬆️promote-after`: `landSealedAppliedV1` (applied paths that are files of any promoted snapshot under the store), `landPromoteAfterV1` (bilingual notice, runs promote, a failure is reported and never fails the landing), real ports (`SEMIO_REPO_SEAL=promote repo --help` child from live code). Wired in `runLandCliV1` after `batch` and single `land` (not on dry run). Texts `promote.after`, `promote.after-failed`.
- Proof: 3 tests (40-round Python set-intersection oracle, both languages, failure and spawn error); land suite 78 pass with the wiring. The real ports (store scan, child spawn) are untested here. Risk: the landing command now waits for the promotion (canary + self-checks) before it returns.

## Proof environment
- `repo stage test` built its overlay in 36 min (load 90-110); proofs ran with direct bun in that stage overlay (`st-FB5-7ffdd9`, only stage files copied in). `repo stage typecheck a` was started and had not answered; b, c, d are not typechecked (the train's gate does).
- Follow-ups: (1) the canary module list duplicates the service command's imports, derive both from one list; (2) crash-loop only counts `crash` rows (a service killed without a row still hits the lost-start limit of 3); (3) AP5's no-shim law scope should include `⬆️promote-after` (it uses no readFileSync).

Update 12/08: FB5c's resident schema was rebased onto FB5b's tree (base = FB5b after, plus the two canary texts); precheck OK for FB5a-d. FF1c (not mine) now reports chain-conflict on 🌐️host@FB5c: it must stack after FB5c.
