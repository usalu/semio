# Can a CLI release reach one worker only?

29 December 2026. Source reading and read-only looks at the store. Nothing was built, run, called or changed. "read" = seen in source or in a file; "inferred" = follows from it, not tried.

## Answer in five lines
1. Today no worker can install a new command by itself and nobody can publish one: holds `native` and `self-reinstall` have `released: []`, and both publication and the install step ask them.
2. The unit that binds to one machine is the hold file: a worker installs only if its origin is in `released` of BOTH holds. A release itself names no machine.
3. Publishing needs `g1-server` released in both. The same hub install then also publishes the same binary for the sync program, record AND sealed copy.
4. The sealed copy is taken without approval or hold by a sync program whose sources have the same digest (live source). So a CLI release from plain live can reach the silent machines' sync program.
5. No command publishes the CLI receipt alone. For one machine without publishing: a person installs there by hand.

Paths: B = `🧰️framework/🛍️products/🦑️repo/🔨️modules`, L = `B/📚️library/🏗️build`, READY = `L/🌐️remote-execution/🛰️sidecar/🚦️ready`, C = `B/💻️client/🔌️mcp`, REP = `B/🤝️shared-worktree/🔁️replica`, S = `/Users/Shared/semio-store/v1`.

## The three added questions

### A1. The receipt the readiness service adopts
- Folder: `S/fleet/green/<triple>/<time>-<id>.json` (`green-generation/🟦️.ts:119-131`, read). Only the publisher `<group>-server` counts (`READY/🧲️fit/🟦️.ts:37`).
- Seal: the receipt's signature, checked against the fleet registry's pinned cache-write key (`C/🔨️build/🟢️green/🟦️.ts:26-30`; `green-generation/🟦️.ts:179-196`). Also smoke passed, not withdrawn (from `S/native/<target>/*/withdrawn.json`), at most 7 days old, every contract file equal or accepted (`🧲️fit/🟦️.ts:33-39`, `:154-157` of the same file). No promotion marker (fit schema). All read.
- The payload is the built-artifacts record of the receipt's source cut in the fleet store (`green-generation/🟦️.ts:134-139`). The worker re-signs it.
- **Adopting it does not touch `fleet/entry/native/repo` on a fleet worker** (read): the install ends with `stageNativeDaemonAfterInstallV1`, which refuses on any machine with `machine.json` (`C/📥️installation/🟦️.ts:119,129`), and `publishNativeAfterInstallV1`, which refuses on a non-server (`:147-150`). Only the command below `~/.local/share/semio/repo` changes. The fallback `adoptPromotedNativeForWorkerV1` (from `v1/native`) fills the release output in the build step, not the entry folder, and is not used by a worker that has a command (`C/🔨️build/📦️release/🟦️.ts:237-266`).
- The command and the sync program are one binary: the daemon is `native/repo replica run` (`REP/🥾️entry/🟨️.mjs:987-1001`); in the store the server's green receipts and `native` records carry the same sha prefixes (`be2ef157`, `fb1d489b`, `25745484`). A worker's re-signed copy has another sha.

### A2. Can the hub give out a receipt without a `v1/native` record?
**No command does it** (read). One install calls `requireGreenPublicationV1` and then `publishNativeAfterInstallV1` (`C/📥️installation/🟦️.ts:92-95`); `publishGreenRepoReleaseV1` has no other caller besides `C/📜️script.ts:27`. There is no switch. The record is skipped only when its own steps fail (self-check, holds), and both publications ask the same two holds. Withdrawing the record afterwards also removes the CLI release, because `fit` excludes a withdrawn binary.

What the record path does, correcting `one-machine-only.md`:
- "About half an hour later" is not automatic. A record is taken only when promoted (`🟨️.mjs:1062`), and a daemon promotes only the exact bytes it is itself running for 30 min (`:1134-1135`; Rust `📤️publication/🦀️.rs` `promote_running`). The hub does not stage its own build (`📥️installation/🟦️.ts:119`). So a new record stays unpromoted until somebody runs those bytes (hand staging, or a sealed copy taken as below) or calls `promote`. `fb1d489b` was promoted by `dwell:g1-m18`, 28 Dec 03:38 (read from `promoted.json`).
- But publication is not inert: `publishNativeV1` also writes a sealed copy `S/bootstrap/code/<sourceDigest>/` holding `bin/repo-<target>` (`🟨️.mjs:1189-1203,1249`). The sync program's updater fetches the sealed binary whose digest equals the sources it wants (`REP/🏃️daemon/🔄️update/🦀️.rs:99-108`, `🔄️native/🦀️.rs:76-92`). I saw no approval and no hold check there. Read in LIVE source; the installed program's bytes were not read, and `one-machine-only.md` reports the same for it from its source. Once a machine runs it, its 30 minutes promote the record for the rest.
- So one-machine-only's conclusion (publishing spreads) holds; the quick route is the seal plus matching sources. It was not tried.

### A3. The `/private/tmp/st501/...` log of g1-m11
- Read: `S/origins/g1-m11/ready-log-native.txt` and `-failed.txt`, 26 Dec 07:03. A readiness loop rooted in a build-contract copy started stage `native`; bash found no bootstrap script there (exit 127). So it wrote to the REAL store under g1-m11's name. The log shows nothing done to the entry folder. Which test it was is not settled (`build-contract` is created by `L/🗂️suites/📜️script.ts`).
- Guard since then: the test preload `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🚧️fence/{📜️script.ts,🟨️.mjs}` (in `bunfig.toml` `[test]`) refuses writes below the fleet store and refuses to hand it to a child (`🟨️.mjs:56-62,120-143,170-182`). Since when: `test-guards-a-stage` landed **28 December 05:18-05:21** (journal `FAST-LANDINGS-AND-TESTS/findings-2026-12-27.md:510`; file times agree). Before it, `foreign-root-stage` (27 Dec 16:01, same journal `:318`) closed the machine-state side.
- **Not fully closed** (read + inferred): only `bun test` loads it (not Rust tests, shell scripts or a plainly started loop); it learns the store from `machine.json` of the checkout, live root or state folder (`🟨️.mjs:42-52`), so a copy that names none, started with the store variable, may get an empty list (inferred, not tried); I found no rule protecting `…/semio/fleet/entry`.

## Two follow-up questions (29 December, by reading; line numbers of live)

### F1. Exit 0 without an install: the stage counts as done
- After a clean exit the loop records the stage with `generation: ports.generation()`, whatever is installed NOW (`READY/🟦️.ts:1381-1383`; adopted runs `:2461`). Nothing compares before with after. The only "exit 0 but nothing there" check is for stage `native` and a missing binary (`:1378`). Read.
- `readyBinaryStaleV1` (`:118`, used `:1084`) compares that record with the installed generation; they are equal by construction, so it does not fire. Done until the stage digest changes. In the `adopt` case the release is then in `releasesTried` and reads as `wait` until the loop restarts (`:1070-1074`). Read + inferred.
- Source: `green` for stage `repo-mcp` (`greenSource`, `:1519`). `heal` only when a heal claim exists (`:1291,1309`). In a fleet that never happens: the group server returns before the healer is created (`runReady`, the `ports.server` branch), and a worker is not eligible (`🩹️green-heal/🔌️real/🟦️.ts:67`). So `heal` in readiness is for a machine outside a fleet only. Read.
- So the quiet `heal` refusal is not reached from readiness on a fleet worker. A second exit 0 without install IS: verdict `adopt`, nothing adopted, release output not fresh, prints `[cli-release.failed] ... (-)` and returns (`C/📜️script.ts`, `PublishingInstallScript`); the stage counts as done. Read.

### F2. Is a hold asked before the build?
**Not on `repo run repo-mcp:install`, except for source `heal`** (`C/🟦️.ts:24-25`). Other places that ask before building: the bootstrap script `setup` (`🔩️native/🥾️bootstrap/🐚️.sh:1564`, before anything) and the native recovery ports (`🏗️build/🚀️bootstrap/⌨️cli/🔌️ports/🟦️.ts:5-8,20`), whose comment says `repo-mcp:build` alone is not asked. The Rust flight and the launcher do not read the holds (searched `installRefusedV1` and `automaticInstallRefusedV1` callers). Read.

Held worker today (inferred from those reads, not tried):
| Path | Source | Build | Then |
|---|---|---|---|
| person or agent: `repo run repo-mcp:install` | none | **full release build**: takes a promoted native record that fits its tree, else compiles (`C/🔨️build/📦️release/🟦️.ts:264-270`; `fit` leaves a non-automatic source alone) | refused at install, non-zero |
| readiness `repo-mcp`, `adopt` | `green`, turned into `green-only` | no compile: takes the release or gives up | refused if the output is fresh, else exit 0 (F1) |
| readiness, `first-install` | `native` stage (bootstrap) | none: stage held, and the script asks before building | not reached |
| `repo-mcp` stage with no installed generation record (`first-install` there) | `green` | may compile, if no green generation can be taken | refused at install |
| background self-reinstall | `heal` | none | quiet, exit 0 |
| `repo-mcp:build` alone (also inside the `workspace` stage's `run-many`) | none | builds; by design not asked | nothing installed |

The first row is the waste: an agent's call on a held worker can compile `repo` completely and only then be refused. The fix would be to ask `installRefusedV1` in the build when the build serves an install; the build target does not know that today. Which build mode the `workspace` stage uses was not checked.

## 1. Which programs a release concerns
- One binary, two installs (A1). "CLI release" = green receipt `S/fleet/green/`; "sync release" = `S/native/<target>/<time>-<sha>/` plus seal `S/bootstrap/code/<digest>/`. Separate folders and records; same bytes and digest on the publisher. Read.
- A worker ADOPTING a CLI release never changes its sync program. The hub PUBLISHING one in the usual way also publishes the sync program (A2). Read.

## 2. What a worker looks at, and how long it takes
CLI (`READY/🟦️.ts`):
- Only workers observe (`:2477`); installed contracts first, releases only if they differ (`🧲️fit/🟦️.ts:146-150`).
- `fits` = no difference; `adopt` = a release passing A1 and fewer than 3 attempts; `wait` = none; `first-install` = no command (`🧲️fit/🟦️.ts:33-39`).
- `fits`/`wait` marks stage `repo-mcp` done without running it (`🟦️.ts:1075-1083`). `adopt` invalidates it and runs `repo run repo-mcp:install` with source `green` (`:1070-1073,1519`). A release tried once is not retried until the loop restarts (`releasesTried`, `:1071-1074`).
- Looks: every turn; idle 120 s, held 300 s, observing 30 s (readiness schema). After a publication plus store sync, roughly minutes to notice, plus the stage itself; the stage duration and herd waits were not measured. No figure for "all workers" is possible while the install is refused.
- Now: newest server receipt is 22 Dec 08:13 (`be2ef157`), its binary is withdrawn, it is just over 7 days old, and all five contract files differ from live. Verdict `wait` is correct (read + inferred).

Sync program: record path needs `promoted.json` (proof), not withdrawn, at most 7 days old; boot and takeover look every few minutes, promotion after 30 min healthy (`🟨️.mjs:828-866,1051,1060-1074`); both ask hold `native` (`:858,1428`; Rust supervise `:370`). Seal path: A2, no hold seen.

## 3. Who can publish today
**Nobody** (read; released lists are empty).
- Publication is refused unless BOTH holds name the publisher; a missing entry also refuses (`L/✋️holds/📤️publication/🟦️.ts:18-31`). Asked in `publishGreenRepoReleaseV1` (`🟢️green/🟦️.ts`, `held()` before and after the build of the receipt) and `publishNativeAfterInstallV1` (`📥️installation/🟦️.ts:147-155`).
- Install step: `installRefusedV1` (`📥️installation/🟦️.ts:64`); build step, source `heal` only: `C/🟦️.ts:24-25`.
- Who publishes when released: only `<group>-server` (`📜️script.ts:26`, `📥️installation/🟦️.ts:94,150`), by `repo run repo-mcp:install` there or by green-heal (`READY/🩹️green-heal/🔌️real/🟦️.ts:67`: workers never heal). A background self-reinstall publishes nothing (`🧲️fit/🟦️.ts:58-60`). A person's `--install-despite-hold` publishes nothing.
- Developer outside a fleet: no store, nothing to publish into; with a store and no `machine.json`: refused (`no-machine`).
- Not guarded by these holds: `replica stage-native --binary`, `replica promote`, `replica withdraw` (`🟨️.mjs:1724-1747`).

**Adoption is stopped too** (inferred from source, strongest finding, not tried): an `adopt` install on a held worker reaches `installRefusedV1`; its source is `green`, not `heal`, so it THROWS the "not installed on this machine" line. With verdict `adopt` the loop ends in waiting, not in a recorded failure (`🧲️fit/🟦️.ts:49-50`).

## 4. Binding a release to one machine
**Not possible in the release.** Receipt and record have no target machine, ring, canary or approval list; the only selectors are platform triple and publisher (read: fit schema `Release`, record shape `🟨️.mjs:1243`). The binding exists only on the receiving side: the `released` lists of `L/✋️holds/🔣️holds.json`, by `originId`.

## 5. Keeping the other sixteen from adopting
- **Holds (already so).** For one machine: add it (and, to publish, `g1-server`) to `released` of `native` AND `self-reinstall`. Side effects, all read from the hold users: on that machine the `native` stage (toolchains) runs again, its daemon takes and promotes published natives, background self-reinstall is free; on the hub, installs, heal and publication are free, which publishes the sync program record and seal (A2). The holds do not stop the seal path on the other sixteen.
- **A person installs by hand on the machine**: the bootstrap `setup --install-despite-hold` (command in the publication schema). Publishes nothing; builds on that machine or takes what its release output gets; agents must never use the word.
- **`stage-native --binary <file>`**: changes only that machine's sync program, not its command; no publication, no hold asked. A later seal or promoted record may replace it (inferred).
- **`replica withdraw`**: stops a release for everybody, not per machine.
- **Stopping or draining the readiness service** on a machine stops all its stages, not just this one; I did not look up the command or its effect on `ready.json`.
- Age alone: a release older than 7 days is not adopted.

## 6. The second path: self-reinstall
- Decided in Rust `L/⌨️command/🛂️admission/🔁️reinstall/🦀️.rs:59-101,366-394`, called where a contract refusal occurs (`🦀️cargo/🦀️.rs:28-49`, `⌨️cli/.../🚀️exec/🦀️.rs:53-55`). It does NOT read the hold file.
- The hold reaches it two ways. (a) Spawners set `SEMIO_REPO_SELF_REINSTALL=off` when `self-reinstall` or `native` is held (`L/✋️holds/🟦️.ts:111-138`; `READY/🟦️.ts:1527`; `L/🚉️land/🧯️brake/🟦️.ts`). Then no flight starts; the caller gets the plain refusal, for cargo, exit 2: "Repository Cargo ingress unavailable: the installed repo is older than the checkout's Cargo contract; reinstall it with `repo run repo-mcp:install`." plus German and a marker (`🦀️cargo/🦀️.rs:18,31`). Nothing says "held". Other verbs print their own stale text (not all read).
- (b) A call without that variable (a shell, an agent) starts the flight with source `heal` (`🔁️reinstall/🦀️.rs:133-141`). The install script refuses it quietly, **exit 0**: "[repo] Automatic native install refused before the build: hold native (held), self-reinstall (held); release it in <root>/L/✋️holds/🔣️holds.json" (publication schema `Texts.en.install`; codes per row).
- Anyone else who cannot prove a person: thrown, non-zero (exact code not checked): "[repo] The native `repo` is not installed on this machine: hold ..., declared in ... Sessions and their agents never use --install-despite-hold."
- Trace on a worker: `~/.local/share/semio/repo/reinstall-run.log` (`.previous.log`) and `reinstall-last.json`. The mesh `log` verb does not return them (its file lists, mesh schema `log`). No store record of its own. On the hub the last one is 27 Dec (failed: launcher handoff refused).
- Store search since 22 Dec (`ready-log-*`, `service-failure*`, modification time): no hold refusal text, no `[cli-release…]`, no awaiting-release line. Many logs carry "The repo install failed ... set SEMIO_REPO_SELF_REINSTALL=off"; that line is printed for EVERY flight, the readiness stage's own included (`🔁️reinstall/🦀️.rs:285-288`), so it is no proof of a self-reinstall.

## 7. Plan to cover `repo-mcp` with the holds (not written)
Note first: installing is already refused by `native` + `self-reinstall`. A `repo-mcp` hold adds that the stage is not even started and shows as held.

Files:
1. `L/✋️holds/🧬️schema/🔣️.json`: `HoldName` += `repo-mcp`; `description` en/de; reason `grant` exists (a new reason needs `Reason` plus `Texts.en/de.reasons`). Do not add it to `Installers` (the `repo` installer is already covered).
2. `L/✋️holds/🔣️holds.json`: `"repo-mcp": {"reason": "grant", "released": []}`.
3. `L/✋️holds/🟦️.ts`: `BuildHoldNameV1`.
4. `L/✋️holds/🧪️tests/{🔣️.json,🟦️.ts,🐍️.py}` (vectors and Python oracle).
5. `READY/🧬️schema/🔣️.json`: `Policy.held` += `{"stage":"repo-mcp","reason":"grant","passable":false}` (`HeldStage.stage` already lists it; degraded texts en/de are generic).
6. `READY/🧪️tests/✋️held-stages/{🔣️.json,🟦️.ts,🐍️.py}`; then check the fixtures that list stage names (`🌅️first-ready`, `🧠️amnesia`, `🥇️kept-failure`).
7. Hard-coded name lists: Rust twin `REP/🔄️native/📤️publication/🦀️.rs:382` with its fixtures; JS twin `REP/🥾️entry/🟨️.mjs:1287` (`holdsOfV1`). (There is no `✋️holds/🦀️.rs`.) No contract file of the CLI fit is touched.

**Danger (read):** installed sync and boot programs know only four names and call a file with a fifth `file-invalid`, which holds `native` on every machine that runs them, released ones included, until they run the new list. Fail safe, but it would block the one-machine sync trial. Cleaner for that reason: give `HeldStage` a `hold` field and let `repo-mcp` name the existing `self-reinstall`; then items 1-4 and 7 fall away.

Consequence:
- `passable: false`: while the stage is stale and held, `tools` and `workspace` are skipped, and the worker serves only what its probes prove (or it offered before) with the installed `repo`, the rest is withheld; with nothing served it is not degraded-ready (`READY/🩹️degraded/🟦️.ts:24-36`). Because `fits`/`wait` mark the stage done first, this bites only on `adopt` or first install (inferred).
- `passable: true` would withhold nothing and run `tools`/`workspace` on the old command. Not right: `DegradedPolicy` says they wait on `repo-mcp`, and `passable` is defined as "no capability, nothing needs it". So `passable` is not needed beyond the required field set to false.

## Not settled
Whether the seal path takes a hub publication in practice; the installed program's updater bytes; which test wrote g1-m11's log; the exit code of the thrown refusal; how to stop the readiness service cleanly; time to reach all workers.

## State of the compile proof and one first step (31 December, 00:06)
- **All six fleet programs compile:** `cargo check`, exit 0 at 00:02:25, on live with `cache-disk-is-declared-stage` (79f06e0b…, 2 files). Without that stage the tool server's build step ends with an error and nobody can build the native `repo`. So it lands before the release, or as its first step.
- **What its landing does to workers:** by the records of 00:05, 14 workers judge their native program as stale already while the stage is held, and all 14 are ready. The case of a worker whose program is current and becomes stale is being tested.
- **Before the release (31 December, 00:10):** `a-worker-keeps-what-it-offered-stage`, in work. Tested on live: a worker whose native program was current and becomes stale while the stage is held reports "not ready" and withholds everything until the first probe answers, in two cases: its readiness role was started before the worker first became ready, or it restarts and cannot read its published record. Today no worker has a current native program, so nobody meets this; after a release many would.
