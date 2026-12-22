# Compiler child rebirth (2026-12-22)

Problem: the funded darwin compiler child is 11776 MiB and was born before the quote grew to base + 6 GiB (about 15 GiB). An image cannot grow in place (APFS resizes only detached images, and the host commitments, the mount, the receipt and the parent journal charge are pinned to its size), so two lanes cannot coexist and no local GIS build fits. `darwinCompilerChildUndersizedV1` was the verdict without an actor. This change is the actor.

## Design

One decision, one custody sequence, one hook per speed.

1. Decision (pure, schema-first): `decideCompilerChildRebirthV1(facts)` in `substrate/🌱️birth/♻️retire/🔄️rebirth/🟦️.ts`.
   - `absent`: no committed child (the ordinary birth acts). `unfunded`: no valid quote. `fit`: pinned size >= quoted size (`darwinCompilerChildUndersizedV1`). `unknown-content`: the store holds a top-level name no rule declares rebuildable. Otherwise `rebirth`.
   - The pinned size is the geometry in the child's own `image.json` (existing `pinnedDarwinCompilerChildGeometryV1`), the quote is the new `repositorySizedDarwinCompilerChildGeometryV1` (`layout/⚓️active.ts`, the quote without the pin; `repositoryFundedDarwinCompilerPlacementV1` now reuses the same function).
   - `compilerChildRebirthRoomV1`: the host keeps its floor through the rebirth (`free + reclaimed backing - initial sparse bytes >= floor`), so a rebirth is never started that the host commitment would refuse after the retirement.
   - Rules (poll 1 s, bound 300 s, content classes, all bilingual texts) live in `substrate/🧬️schema/🔣️.json` (`Rebirth`).
2. Custody sequence `rebirthCompilerChildV1(ports, control, mode)` (ports: gate, holders, content, room, retire, birth, born, publish, say, pause, now; the real ports are `🔄️rebirth/⚙️ports.ts`):
   - `gate`: an exclusive queued request on `native-fixed-image:<child directory>`, the very image lease every adopted compiler holds shared. That resource has an unbounded writer preference (`leases/🧭️order/🔣️policy.json`, prefix `native-fixed-image:`), so the request is granted only after every running compiler released the image, and commands that arrive meanwhile wait in their queue instead of failing. `waiting` mode queues up to 300 s; `opportunistic` mode tries once without waiting.
   - While it waits: the holders are named once (image lease, mapping lease, lane locks, processes with open files, via `compilerLeftoverHoldersV1`; never this process), and each second a `compiler-child:rebirth-wait` progress row is published. Nothing is ever signalled (a test asserts the sources contain no kill).
   - Granted: lane locks and open files without a lease are checked (poll again, bounded, when one exists); the store's top-level names are read (the image is attached when it is not mounted) and the decision is taken again (another command may have reborn it meanwhile); the host room is checked. Then the gate is released.
   - `retire`: under the original Rust writer, the one journal allocation of the child is selected by `selectDarwinCompilerChildAllocationV1` (owner, policy, parent backing identity, directory, both sizes and charge must agree; exactly one row) and retired through the existing funded retirement (`retireRepositoryCacheStoreFundedChildStorageV1`, mode `recoverable`: its exclusive maintenance drains again, detaches, removes the backing, discharges the parent charge).
   - `birth`: `fundDarwinCompilerChildV1` (the body of the ordinary provisioning, extracted unchanged into `🛠️setup.ts`) in the same parent scope for the placement quoted after the retirement (no receipt, so the sized quote); host commitment, funded creation, mount and receipt are the existing birth. `born` verifies committed and exactly the quoted size; then provisioning adopts it again (custody rows, adopted mount).
   - A failure after the retirement leaves no child; the next command that needs the lane births it at the new quote (nothing to repair).
3. Hooks (`🛠️setup.ts`):
   - `rebirthUndersizedDarwinCompilerChildV1(invocation, control, mode)`.
   - `ensureDarwinCompilerLaneV1` (runs at the start of every compiler-lane command: `run`, `cargo`, `test`, `dependencies sync|ensure`, `cache gc`, `dev playground`, the native preparation) now attempts an `opportunistic` rebirth when the lane is committed and present. It costs a size comparison when the child fits, never waits and never prints when the child is busy.
   - `repo tools setup all [role]` (`runtime/🟦️.ts`, darwin) runs the `waiting` rebirth before the provisioning.

## Content of the child: preserved or rebuildable

Top-level names of `m/` (inspected on the live child, 7.5 GiB used): `u` 4.1G, `cargo` 2.0G, `published` 0.9G, `b` 0.5G, `t` 50M, `components`, `configuration`, `cargo-digest-memo.json`, `compiler-release.json`, `compiler-prototype.json`, `storage-events.jsonl`, `pinned`, `tmp`.

| name | what it is | after rebirth |
| --- | --- | --- |
| `u` (units, lanes, sealed, `k` lane locks) | unit cache and lane images | refills from the fleet and local cache |
| `cargo` | CARGO_HOME (registry, git checkouts) | refetched on the next cargo; needs the network or the fleet vendor cache |
| `b`, `t`, `tmp`, `components`, `configuration`, `cargo-digest-memo.json` | build outputs, scratch, component-pass runs (already trimmed), memo | rewritten by the next build |
| `compiler-release.json`, `compiler-prototype.json`, `storage-events.jsonl` | charge receipts and journal of the lane's own workspaces (4 GiB logical each) | written again on the next compile (`repositoryCompilerReservationV1` creates them when absent); they belong to the retired journal |
| `published/<hash>/{prototype,release}` | published compiler products (`repo`, `repo-dispatch`, `semio-plugin-describe`; 0.9G) | rebuildable products of the compile stage, NOT preserved. The running `repo` binaries on this Mac live at `~/.local/share/semio/repo/g/<hash>/repo`, not in the child (`ps` shows pids 10497, 26234, 96383 from there), so nothing running depends on it |
| `pinned/<hash>/{prototype}` | empty marker directories (0 B) that pin published entries | meaningless without `published`, recreated with it |

Decision: nothing needs a copy. Unknown top-level names are not rebuildable by any rule, so they refuse the rebirth (`unknown-content`, bilingual message naming them) instead of being destroyed. System volume names (`.fseventsd`, `.Spotlight-V100`, ...) are declared. The first compile after the rebirth is cold for `published` and `cargo`; a cached `published` copy would need journal charges for each artifact, which a raw copy would not carry, so a move was rejected as unsound.

## Safety while fleet checks keep arriving

- Nothing is killed or force-detached; the only waits are queue waits.
- `waiting`: from the moment the gate is queued no new shared admission of the child is granted (unbounded writer preference), so the child drains even though the fleet starts new checks all the time. Running checks (minutes) finish. Cost: new fleet checks wait in their queue for the drain, up to 300 s; after the bound the request is withdrawn and the child stays (`busy`, holders named), and the next `tools setup all` retries.
- Window: between releasing the gate and the retirement acquiring its own exclusive maintenance, queued commands ahead of it are admitted and the retirement drains them once more (it has no progress row of its own while it waits). A command that resolved the old placement and queues behind the retirement wakes after the child is gone and refuses its adoption once (it does not hang); the fleet re-queues it. This is the one fleet-visible effect, and it is not verified on real hardware.
- `opportunistic` (every command start): acts only when the gate is granted at once and no holder exists; otherwise it is invisible.
- Not verified here (no cargo, no real hdiutil, shared fleet): the real ports against a real image; `tsc` over the whole project runs out of memory on this Mac, so the new files are only load-checked (`bun`) and covered by the tests below.

## Files

- `substrate/🧬️schema/🔣️.json`: `Rebirth` rules and texts.
- `substrate/📍️layout/⚓️active.ts`: `repositorySizedDarwinCompilerChildGeometryV1`; the placement uses the shared sizing function.
- `substrate/🌱️birth/♻️retire/🔄️rebirth/🟦️.ts` (decision, room, texts, sequence), `🧾️allocation.ts` (allocation selector), `⚙️ports.ts` (real ports).
- `substrate/🌱️birth/🛠️setup.ts`: `fundDarwinCompilerChildV1` (extracted), `rebirthUndersizedDarwinCompilerChildV1`, hook in `ensureDarwinCompilerLaneV1`.
- `library/🏗️build/⌨️command/⚙️runtime/🟦️.ts`: `tools setup all` runs the waiting rebirth first.

## Tests (bun, SEMIO_LANGUAGE=en)

- `🔄️rebirth/🧪️tests/🟦️.json` + `🟦️.test.ts`: content classification (18 names), decision table (12 rows) against an independent SQLite reading, host room (6 rows) against SQLite, bilingual text placeholders, and 16 custody sequences with fake ports (fit, absent, opportunistic held/idle/lane-lock, waiting idle/slow/polling/bound, unknown content, no room, concurrent rebirth, birth failure, wrong size, cancellation) asserting the exact event order, that progress is published only while waiting, and that nothing signals a holder.
- `🔄️rebirth/🧪️tests/allocation.test.ts`: allocation selector, 13 rows against SQLite.
- `🌱️birth/🧪️tests/ensure.test.ts`: the ensure oracle now also decides the opportunistic rebirth (exactly when darwin, authorized, quoted, committed and present).
- Whole `🏗️compiler` directory: 174 pass; the 5 failures are not from this change (`provisionDarwinCompilerLaneOnceV1` renamed in an old preflight test, `describeHostCommitmentHoldersV1` missing export, receiver admission, production stage loading).

## Triggering it

Focused trigger: `SEMIO_LANGUAGE=en repo ./📜️script.ts repo tools setup all worker`. The plain `repo tools setup all worker` is served by the installed binary when its embedded contract is older than the checkout and then never reaches the rebirth; the `./📜️script.ts repo ...` form always runs the checkout code. On darwin the waiting rebirth runs first (up to 300 s, progress and holders printed, nothing killed), before the dependency stages. If it times out ("busy") it leaves everything as it was; run it again in an idle window. Verify with `df -h ~/.l/3f08/x/p-16c1dec9/m` (about 15 GiB afterwards).

Do not run it while a long holder (for example `dev mcp build os`) uses the child: the queued exclusive request makes later compiler commands queue behind it for up to the bound.

Compiler-lane commands (`repo cache gc`, `repo cargo ...`) try the opportunistic variant and act only when the child is idle at that instant. `SEMIO_COMPILER_CHILD_REBIRTH=waiting` makes them wait like setup does.

## Gate fix and the dependency reference failure

- Gate: the queued request now uses `control.signal` for both the signal and the control (a different signal fails with "Original lease signal identity required") and bounds itself with `timeoutMs`. Live runs of this were served by a stale promoted snapshot, so it is verified by tests only, not yet by a real run.
- `Unknown or obsolete live dependency reference retained` (text `storage.unknown-or-obsolete-live-dependency-reference-retained`) is thrown by `selectRepositoryDependencyRetirementCandidateV1` in `package budget/.../setup/retirement/🟦️.ts` when a live generation references a generation the store does not know. Retiring obsolete generations is best effort, but only the roster refusal was tolerated, so this one aborted `tools setup all` (exit 1) after the store was prepared. It is now tolerated the same way: `graphRefusalV1` recognises it, a bilingual warning `dependency-store.graph-unknown` is printed, nothing is retired this time and the next setup replans from the store. The selection itself still refuses; test `setup/retirement/tests/graph-refusal`. The store's actual dangling reference was not inspected (no plan dump was obtained), so the underlying data cause remains unknown.
