# Replica Preflight Read-Only Audit — 2026-12-13

At 07:52 UTC the owned `repo replica status --json` reported g1-m17 reachable but still retired by g1-server pending the stale-base publish guard level 2; 100,725 incoming entries, zero publish/apply samples, and shared-source trust verifiedMs null. It reported daemon PID 73261, not the earlier PID 22530. Local `.cache/f/daemon.lock` and `.cache/f/health.json` independently named 73261; health recorded code digest `c1059e4ff17d1f144e4f860c25304e9fb33de67dba9877fc21fa3508fac4c726`, pending null, and unverified trust. These fields do not assert the implementation guard level or bind this digest to an independently attested level-2 build. A process change and pending null alone do not prove an updated guard. The recorded converge status has no items but does not override the unverified manifest, retirement, and incoming backlog.

The documented safe lightweight observation is `repo replica status --json`. `repo replica verify --json [--worktree <path>] [--store <path>] [--language en|de]` is described by owned help as comparing the shared tree, local state and folded store, with no apply flag; it is a candidate verify-only comparison, but help does not attest side effects or bounded cost. It was not executed under the no-expensive-scan instruction, so neither its implementation nor actual convergence is established. Help exposes no separate bounded verify-only convergence preflight or daemon guard-level query.

The blocker is the coordinator retirement and lack of an authenticated mapping of this live daemon code digest to level-2 protection, together with the unresolved manifest gap/refused put and unverified state. Coordinator-owned evidence of the exact running implementation and reviewed resolution of pending conditions are required before any re-admission or applying action. No restart, confirmation, sync, re-admission, write to the network, or verification scan was performed.

## Source trace — 08:02 UTC

Native command registration dispatches to `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🚦️verbs/🔍️replica-verify-verbs/🔍️verify/🦀️.rs`. With a held daemon lock, lines 150–175 write a nonce-bearing `.cache/f/verify-request.json`, wait up to one hour for `verify-report.json`, repost on daemon identity change, and remove the request on cancellation or timeout. Thus the command is not literally write-free. With no daemon, it takes/releases the lock and uses `check_scoped`: `compare` scans and hashes shared files, compares state and folded manifest, and `compare_index` invokes index verification; loose-object scoping may invoke read-only `git cat-file --batch-check`. It returns drift, refused paths, and status; the comparison body contains no apply, publish, or tree deletion. This does not establish side effects of every locked-open or backend call.

The repository TypeScript daemon counterpart `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts:1009` removes the consumed request and :1019 writes and atomically renames a report. Its turn at :4183 invokes `verifyV1` without an apparent retirement predicate. That verification at `…/🔁️replica/🧮️operations/🟦️.ts:322` loads local state and folds store into temporary in-memory tables, scans and hashes paths, compares and reports; it does not explicitly apply or publish, nor explicitly persist trust or clock. Its optional symlink capability check calls `linksWork` which creates and removes a temporary symlink under the local tmp directory. Normal daemon turns independently run repair/publish work, so a concurrent comparison is not an isolated frozen snapshot. The current native command asks the existing daemon; the exact running daemon implementation and its retirement handling have not been independently bound to this TS counterpart. No conclusion that a retired origin will answer, nor that verification updates trust, follows from this trace.

The focused run `🗑️generated/layout-witness-reactor-focused-0002.log` records generated producers mutation-schema-document-index, schema-entity-catalog and ui-contract rerunning because three Cargo unit-cache lane TypeScript input digests changed. A potential speed improvement is finer owner-declared producer inputs and independently verified invalidation boundaries; do not suppress those inputs without proof. No source was changed or verifier run.

## Refresh — 08:39 UTC

The read-only status showed an automatic daemon handoff to PID 4686 and code digest `a20abbe021afa1dc624afb1a89558f96ef1059ced32b135650924ddccd3ea0e8`. The host remains retired by the same stale-base guard and shared-source trust is still null, with zero publish and apply samples. An ignored, mode-0600 custody delta rehashed 13 selected files with no omissions. Archive SHA-256 `0958d3875dd3d78d049dfb176b39db6ab7a5ae88f97336abc1278fc7167626c2`. No shared-tree rejoin, merge, or restart was applied.

## Refresh — 09:00 UTC

The same daemon for g1-m17 was live and the coordinator retirement still applied. Shared-source trust was unverified, with no publish or apply samples. The daemon reported a running fleet verification sweep. An ignored mode-0600 custody delta rehashed six more selected files, including the compiler isolation and the current Original clock work. Archive SHA-256 `71ab11d8e133cbd042384d2e9e923c9eaf15f68c6b0bf56fb976850e515d7088`. No merge, forced rejoin or daemon restart was run.

## Refresh — 09:34 UTC

The daemon automatically changed to PID 42427. Coordinator retirement remained active, shared-source trust was still null, and no publish or apply samples were reported. The incoming queue named 88,828 entries. Queue size alone does not establish local tree convergence. The host continued working from registered local tooling under the existing retirement fence.

## Refresh — 10:07 UTC

Daemon PID 42427 is live, the coordinator’s stale-base retirement is still active, and shared-source trust still has no verified timestamp. The incoming queue was 80,896. The general status line reported converged while the retirement and trust records remained open. Local work proceeded using the registered repo entry point. A separate ignored, mode-0600 custody archive preserved both the window-range repair and first interaction permit repair. Its content rehashed to `de3eb13e49f8bd625238571413a098acd89b5671eba63891ba4db636825984b7`. No forced rejoin or overwrite was performed.

## Custody delta — 10:13 UTC

An ignored, mode-0600 archive now preserves seven additional exact files, including the final interaction scope and one-worker routing, the reactor allocation law, and the repaired application ingress. All archived file bytes were rehashed and the archive SHA-256 is `e5b7a90a8b443ed77cbf93e3d8b521e96e131deb66a1e2c4c143bf59ac4dc626`. This was a local copy with exclusive creation.

## Refresh — 10:37 UTC

The same live daemon, PID 42427, remains under coordinator retirement and has no verified shared-source timestamp. The incoming queue reports 80,360 entries while the general convergence field reads `converged`. The specific retirement and trust records remain the source-admission blockers. The status command was read-only.

## Custody delta — 11:16 UTC

Ten selected files covering the final hover routing and mounted regression, IDML declaration, and storage diagnostic were archived locally with exclusive creation under the ignored ticket output folder. All entries rehashed successfully. Archive SHA-256 `5c941e1a211234bfbd8b4871500d1a3c626eb9225020e46700efeb00c0dc4838`.

## Refresh — 11:30 UTC

The daemon changed automatically to PID 29134. Coordinator retirement remained active, shared-source trust still lacked a verification timestamp, and the incoming queue reported 72,901 entries. The general convergence field still read `converged`. The specific retirement and trust records remain open. No restart or re-admission was requested.

## Refresh and custody — 11:58 UTC

Read-only status for `g1-m17` reports live PID 29134, coordinator stale-base retirement still active, and no verified shared-source timestamp. Incoming queue is 67,153. The separate convergence status continues to say `converged`. No local apply, re-admission or restart was requested.

Nine exact files covering sealed dependency recovery, its child timeout work and Layout I/O PDF dependency narrowing were saved to an ignored local archive with exclusive creation. The saved source bytes and each current file rehashed identically and the archive permissions were 0600. The archive SHA-256 is `dca8aa5a0615529d83316f825e475f4371c8a1cabe86661344618cb4d7e1416f`.

## Bounded guard identity comparison — 12:16 UTC

The saved 11:56 status still records g1-m17 retired, shared-source trust verifiedMs null and a nonempty incoming queue. A later bounded read of the coordinator store origins/g1-m17/attest.json and origins/g1-server/attest.json found both self-report code and daemonDigest 5d0a678bd3b0338adfe9a3060b9e1367d17e5bf5696e8fb89ccaf758bdb802ae and publishCode 3. The local report has sync false and 45,396 incoming; the server reports sync true and zero incoming. These are point-in-time reports, not a convergence assertion.

The corresponding store bootstrap code sealed.json lists one 71,708,960-byte native binary. Its bounded SHA-256 read yielded 25cedc96cbb0be85d43d1985a63fadda4a5c38552903ecadcdf09deca902616d, exactly its manifest file digest. Local health and daemon.lock named the same code and PID 29134; the boot beat identified PID 29134 as a worktree process. The origin attestations are self-reported store records, and this read established neither a signed capability nor an independent binding from the running executable image to that sealed binary and its guard behavior. Equality and publishCode 3 do not establish current coordinator authorization, lossless convergence, trust, or safe readmission. No replica executable, verify, apply, publication, restart, or admission action was invoked.

## Custody delta — 12:20 UTC

Two more ignored archives were created exclusively and verified against the current bytes of all 31 archived inputs. The 24 Layout relink and window-action files rehashed to `9ea77bf05fe62c7d464caaaf34317d5da73e68f9b49ac567f081932e62645cdd` as an archive. The seven Original-query contract and consumer files rehashed to `e3cf398d20994b1b9f5d9541c1fd7836428c7aeb98f4b2b7f4316e48aa5fd9af`. Both archives have mode 0600.

## Refresh and custody — 12:37 UTC

Read-only status for `g1-m17` still reports PID 29134, coordinator retirement, shared-source trust with no verified timestamp, and 67,019 incoming entries. The general status still reads `converged`. The current code digest matches the earlier bounded bundle and self-attestation comparison. Local publication eligibility has not been established.

The thirteen exact source files for the page-command and STEP background geometry owners, current shared manifests and catalogue world-coordinate schema were copied into an exclusively created ignored archive. Every archived entry was independently rehashed against its original current bytes. The archive is mode 0600 and its SHA-256 is `17afefaa8dead81fbade5b1a1a09569747cfba474c5678cdf4742ee729269959`.

## Refresh and custody — 13:06 UTC

Read-only status still shows g1-m17 retired by the coordinator, PID 29134, 66,407 incoming entries and no verified shared-source timestamp. The general convergence field reads `converged`. Active development remains on the registered local entry.

An additional ignored mode-0600 archive now preserves the six presenter/observer/test source files and the live Hub Layout manifest. All seven exact source inputs and their saved content match and the archive SHA-256 is `c575da77c980d63c0ee16b7a40bf388202db80e25e97b0439c87b1f336665fb2`.

## Custody delta — 13:13 UTC

Eleven exact export and presented-receipt inputs were copied into an exclusively created ignored archive. It includes the typed WebP parser, its fixtures, the real export manifest, the child-pipe observer and its signed-journey consumers. Each saved entry was verified against its current source. The archive is mode 0600 and its SHA-256 is `4cf40fe6d2cf7607750f19a427cc07f78ee03a7f25ec1eef38f8af494edd31d7`.

## Custody delta — 13:34 UTC

Fifteen exact Rust, Darwin observer and receipt source/test inputs for the checked AppKit window-number join were captured in a fresh ignored archive. Every saved entry rehashed against its current source. The archive is mode 0600 and its SHA-256 is `e87081b7bbbe24fe8eb9db17578402d6925ac3ce597bbc68d24f2980c92f1d16`.

## Read-only sample, 13:46 UTC

The active daemon remains PID 29134. The coordinator’s stale-base retirement is still present. Shared-source trust has no verified timestamp, and the incoming queue is now 66,096. The broad status continues to report converged. These fields do not establish that the shared worktree is safe to rejoin.

A bounded comparison of the four reported missing blobs found exact local bytes for the coordinator’s `post-crash-convergence-2026-12-11.md` at content digest `c1d4f959a97333211d98692eae5f141bc1a61b62d87af12a8df807ac4ae01ec0`. That immutable object was absent in the sampled store. None of the other three matched the live source or current held cut. The documented repair belongs to the normal daemon’s hash-verified blob-wants route. The installed replica interface has no one-blob repair command. No store or worktree mutation was made.

## Read-only sample, 14:11 UTC

The reachable g1-m17 daemon remains PID 29134 with coordinator retirement active, 66,057 incoming entries and an unverified shared-source timestamp. Selected local source and notes from this work were preserved in additional exclusive mode-0600 archives, with 18 and 17 entries rehashed. The archive SHA-256 values are `f4fbe189951903c045c830acb3500bd8522ba5b9476032d144b77fade56342a1` and `53874d2b66039460674ef502510b545b7141f6d9c3fe3d678761383e3e287ad7`. The reachability field and general converge status do not change the retirement and trust result.

## Read-only sample, 15:09 UTC

The daemon automatically changed to PID 12663 and reports running and reachable. Incoming entries are down to 52,821. The coordinator retirement remains in force and shared-source trust still has no verified timestamp. Local guarded work continues. The separate 12-entry facade custody archive rehashed at `de813098e86de7775b391883c4e73cdfe6300ad90e33f3da12ddf2954d253756` with mode 0600.

## Read-only remote execution check, 15:31 UTC

The repository reported a configured Darwin ARM64 remote execution contract with fleet facts generation 13. Its capabilities probe returned Unauthorized, with no authenticated execution capabilities, scheduler worker result or token receipt. The local Native and signed React launchers continue on the registered native path.

## Read-only sample, 16:16 UTC

The reachable g1-m17 daemon changed again automatically to PID 58194. The coordinator retirement remains visible and the incoming queue decreased to 21,732. Shared-source trust remains unverified. The general convergence field reads `converged`. No forced rejoin, restart, publish, apply, or verification scan was initiated.

## Custody delta, 16:24 UTC

Nine exact source, fixture and evidence inputs for the restart witness and decision follow-ups were preserved in a new exclusively created ignored archive. Every saved entry rehashed against its original source. Mode 0600, SHA-256 `7961afc59899f54a5cb448d13c21ace32226a64bb1982261a576f4957fb40aed`.

## Read-only sample, 16:49 UTC

The reachable g1-m17 daemon reports PID 6061, 21,706 incoming entries, coordinator retirement, unverified shared-source trust and the broad convergence flag. No restart, rejoin or shared-tree write was initiated. A separate verified eight-entry custody archive for current observation and recovery inputs has mode 0600 and SHA-256 `6c9f5e9c920cb7fa3d79b9e707ddcdd0e4a878072e3ba51ea2de4f5899e7fd3d`.
