# 🔎️ Who reads the sealed copies in the store (1 January 2027, about 10:20)

The copy in question: `v1/bootstrap/code/<sum>/` with one file `bin/repo-darwin-aarch64`, named by the sha256 of the program. Nothing in `v1/native`.

**Update 10:20:** trial T1 was run and confirms row 1 (section 5).

**How far this goes.** "read" = the line was read on live, on this Mac's installed boot program, or with `git show` at `d9a463a0f42` (21 Dec) or `a654c062bcc` (22 Dec). "measured" = looked up in the store or the entry folder. Only trial T1 was run (section 5); nothing was built. The commits of 21/22 December need not be byte-equal to the installed programs.

## Answer in one paragraph

One automatic reader can take the copy and RUN it: the boot program's native health gate (`offeredNativeV1`). It does so only on a darwin-aarch64 machine that has no `native/repo`, and only when no better copy is found. It chooses by attestation count and `createdMs`, not by name. Every running Mac has a program file (they run native), so none of them is exposed today. Machines that come back without one are exposed. A second way is manual: mesh `adopt <sum>`.

Paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`. `boot` = `🔁️replica/🥾️entry/🟨️.mjs`.

## 1. The table

| # | Reader | Who runs it, when | On the unknown copy | Chooses by | Can take it |
|---|---|---|---|---|---|
| 1 | Boot gate `gateNativeV1` -> `offeredNativeV1` | boot program; a script daemon runs, engine `auto`, no `native/repo` | copies the program into `native/repo`, self-check, runs it | attest count, then `createdMs`; file `bin/repo-<target>` | **YES** (conditions in 2.1) |
| 2 | Mesh `adopt` + `meshAdoptNativeV1` | a person or tool: `mesh call <Mac> adopt <digest>`; the healer calls it only with a script pin | streams it, stages it | the digest given | only if named; trial T3 |
| 3 | Boot fallback ladder (`storeOffers`, `fetchOffer`, `fallback`) | boot program, worktree code does not start and no native runs | downloads it into `<entry>/code`, finds no script, skips | attest count, `createdMs` | no (downloads) |
| 4 | Boot `hydrateIncompleteV1` | boot, worktree lacks files | may copy `bin/...` into the checkout if no other sealed code works | `createdMs`, attests | no (file only) |
| 5 | Script supervisor `🔁️replica/🛟️supervisor/🟦️.ts` | script daemons, worktree code does not start | fetches, start fails, refuses the digest | attest count, `createdMs` | no |
| 6 | `upgradeCandidateV1` / `stagedUpgradeStepsV1` | script daemons only | rejected: no `📜️script.ts` | pin, `createdMs` | no |
| 7 | Rust `upgrade_candidate` | a test only | - | - | no |
| 8 | Rust `native::fetch` / `offered` (updater) | running native daemon, code on its disk changed | fetches only that digest | digest | no, unless the disk already holds this program |
| 9 | Rust `native::sealed` (`store_holds`) | native daemon with `sealed_only`, at start and on recheck | the program with this sum counts as sealed and may SEND | sha256 of the file row, any folder name | no switch; it unlocks sending where this very program runs |
| 10 | Canary lists (`🏃️daemon/🛡️fleet` `offered`, `🧮️operations/🟦️.ts:538`) | native and script daemons | listed as "has a snapshot" | digest | no |
| 11 | Rust `share_code`, `seal` publish | running native daemons | not counted as a module snapshot; counted by the pruner | `files/<top folder>`, digest | no |
| 12 | Pruners (`prune_store`, `pruneStoreCodeV1`) | after a daemon shares or publishes code | counts it, may remove it | `createdMs`, attest, pin, records | removes, see (c) |
| 13 | Healer `healDigestKindV1`, `healPinnedV1`, `adopt-code` | mesh sidecar | kind `native`; never the pin | script in the seal | no |
| 14 | Boot channel `bootChannelV1`, `sealedTreeV1`, `pinFloorV1` | boot program | needs the script / boot files; floor reads only the pin | files in seal, pin | no (takes one of the scanned slots) |
| 15 | Mesh `ensure` (Rust) | `ensure` when the mesh is down | rejected: no mesh program | newest 24 folders by mtime | no (takes one of 24 slots) |
| 16 | Provisioning `🗺️topology/🥾️provision` (`.sh`, `.ps1`) | an un-joined machine | only if the hub's attested copy is missing: newest `createdMs` wins and its `bin/` file lands in the checkout | hub attest, else `createdMs` | no (not run) |
| 17 | Compaction `🗜️compaction` (`.rs`, `.ts`) | compaction | removes only `._*` files | name prefix | no |
| 18 | Landing stop `sealed-programs.py`, called by `apply-stage` | each landing | **STOPS every landing below 🧰️framework** | folder has `files/bin`, sum not in its list of ten | no (stops) |
| 19 | `W/daemon-digest-watch.py` | a running watch | says "unknown sealed sync program" and ENDS | `files/bin/repo-*`, ten known | no (ends) |
| 20 | `FAST/no-program-in-the-store.py` | a running watch | says so and ENDS (exit 1) | `"bin/repo-` in the seal | no (ends) |
| 21 | `T/program-watch.py` | a running watch | prints a line | `files/bin` | no |
| 22 | `T/copy-in-the-store.py` | by hand | lays, watches, takes away | the sum | - |

`sender-start-guard.py` and `unsealed-guard.py` read origins, not the copies (read).

## 2. Proofs

### 2.1 The boot gate (read)
- `boot:1314-1320` (installed hub file: `gateNativeV1`, about line 1292): with no `native/repo`, first `upgradeNativeFromStoreV1` (reads `v1/native` only), then `offeredNativeV1`.
- `boot:1272`: `for(const offer of await storeOffers(...))`, `if(file===undefined)continue;` then hash check, then return. No name, pin or floor check.
- `boot:592`: `offers.sort(... right.healthy-left.healthy||right.createdMs-left.createdMs ...)`. `healthy` counts `attest.json` with `now-wallMs<600_000`, by the machine's own clock.
- After the take: only `selfCheckV1`. No comparison of the program's source digest. `native/repo.digest` gets the folder name.
- `v1/native` gives nothing today: `nativeUpgradeV1` wants a promoted record younger than `maximumAgeMilliseconds` 604800000 (7 days). The darwin one is of 21 December (measured). So the gate goes on to the sealed copies.
- When it is called: `boot:929` `if(spec.native===undefined&&...upgradeV1(context))`, every 10 minutes (`GATE_RETRY_MS`). The call at `boot:1430` needs an existing file, so it does not fetch.
- `boot:823` and `1428-1430` on live pass no store while the hold `native` holds the machine. `✋️holds/🔣️holds.json` has `"released": []`. The installed boot of THIS Mac (the hub) has no such hold (measured: no `nativeReleaseHeldV1`, boot version 57 like live). The 21/22 December commits have none either. Which boot each other Mac has: not known.

**Conditions, all needed:** darwin-aarch64; boot program that knows the gate (`offeredNativeV1`, in the code since 9 December); no hold; no `native/repo`; engine `auto`; a script daemon running; and the copy first in the order among intact copies with the program. Today the copies with a fresh attest are e13d499a, 48ceffa6 and 8c3af72f. The new copy is ahead of them only if (i) none of them has an attest younger than 10 minutes as that machine sees it (wrong clock, slow or silent store reads), or (ii) their files cannot be read in time. In case (i) the order is `createdMs`, and a copy laid with the time of now is first.

**This path has run before (measured).** The hub's `native/repo.digest` is `8c3af72f...`, and `entry/code/8c3af72f.../` holds only `bin/repo-darwin-aarch64`, both of 21 December 06:37:49. A binary-only copy did switch this Mac. Which of rows 1 or 2 did it is assumed, not read.

### 2.2 Mesh `adopt` (read)
`🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs:1123` `meshAdoptStdinV1` takes any digest with a `sealed.json`; `:1139` `meshAdoptNativeV1` stages `bin/repo-<target>` with `sourceDigest` = the folder name; `:1771` the verb. `stageNativeV1` refuses only if the self-check REPORTS another source digest. `healer:365` calls it only for `adopt-code`.

### 2.3 The upgrade candidate (read; confirms worker-readiness)
- Rust `🛟️supervisor/🦀️.rs:143`: the only caller is `🛟️supervisor/🧪️tests/🦀️.rs:174`. `git grep` over this module at both commits finds no other.
- TypeScript: `🔁️replica/🟦️.ts:4089` `upgradeToSnapshot`, from the heartbeat `upgradeTimer` (`:4870`; `:4639` and `:4808` at the two commits). Only the script daemon.
- `🆕️newer-code/🟦️.ts`: `if(!await carriesReplicaV1(...))continue;` in `fetch` (`:128`) and in `upgradeCandidateV1` (`:223`). `carriesReplicaV1` wants `<moduleRoot>/🔁️replica/📜️script.ts`. It came in on 11 December and is in both commits.
- g1-m19 runs code of 8 December. The file `newer-code` did not exist then (no commit at that path). What its daemon does besides is not checked.

### 2.4 The other rows (read)
- Row 3: `boot:1448-1450` `const script=supervisorOf(...)`; `if(script===undefined)return undefined;`.
- Row 5: `🛟️supervisor/🟦️.ts:640-652` runs the fetched folder as code and refuses it on failure.
- Row 9: `🛟️supervisor/🔏️code/🦀️.rs:42` `store_holds`; `🏃️daemon/🦀️.rs:253`, `:434`; the sum is that of the running file (`🩺️report/🦀️.rs:15`).
- Row 13: healer `:214` kind `native` for bin-only seals; `:223` the pin wants `📜️script.ts`; `:42` verdict. The first two functions are also in both commits.
- Row 18: `sealed-programs.py` exits 1 on any `files/bin` folder outside `KNOWN`; `apply-stage.*-candidate.py` print STOP and exit. The live `apply-stage.py` itself was not found; the candidates and the backup in `~/.local/share/semio/` carry the call.

## 3. Machines that are off, silent or odd

Measured from `origins/<Mac>/` at 10:10. Native or script is told from the key order of `attest.json` (the Rust writer sorts the keys, the script writer does not): a strong sign, not a proof.

| Machine | What it runs | At its start | Takes the copy? |
|---|---|---|---|
| g1-m12 (not silent: reports now, sync paused) | macOS, native, code b26c691e, no copy and no record of it | runs its own `native/repo` if the gate pass fits; `v1/native` gives nothing (older than 7 days); reads no copy for code. If the self-check fails it runs the script daemon and, the file being there, fetches nothing | no |
| g1-m04 (190 h) | Linux, script, 1f7461ce | gate looks for `bin/repo-linux-x86_64`; the ladder may download our copy and skips it | no |
| g1-m05 (11 h) | Windows, script, e603f793; healer order `adopt-store` of today, done 4 h ago | same; `adopt-store` ignores the worktree script, downloads, needs a script | no |
| g1-m19 (565 h) | macOS, script, 7cd93c71, protocol 2 | old boot program (version not known; the code of 8 December has boot version 8: no gate, fallback needs a script). After it catches up and gets a current boot without the hold, and if it has no `native/repo`: row 1 | **needs a trial / a look** |
| g1-m09 (no report ever) | only `fleet-auth.json` | unknown; if it is a Mac that gets joined with no `native/repo`: provisioning takes the hub's copy (row 16), then row 1 | **needs a trial / a look** |

A darwin Mac that loses `native/repo` (rebuilt, cleaned) is in the same case as g1-m19.

## 4. The five questions

**(a)** Script daemons only; never takes it (needs `📜️script.ts`). The Rust function is called by a test only.

**(b)** Script code from a store copy: only a copy with the supervisor script. A native program from a copy it does not know: **yes**, through the gate of row 1, and only without `native/repo`. `last-good` is local and holds script code only.

**(c)** Removers: native daemons (`share_code` when the newest module copy is older than 30 minutes; `seal` publish once, 10 minutes after a start), script daemons after sharing, and `copy-in-the-store.py away`. Rule: keep the newest 4 by `createdMs`, plus every `code` in any `attest.json` (no age limit, both commits), every pin, every source digest of a `v1/native` record (the script pruner also keeps leased ones). Before the first Mac names the sum only its rank protects it: four newer copies and it goes. Measured today: four copies between 08:44 and 09:44, and the pin changed again about 10:15. So an hour is **likely, not sure**. After the first Mac attests the sum it stays. It pushes out only the fourth-newest unattested, unpinned script copy; the ten programs there now stay protected as before. (Worker-readiness wrote that the attest protects only while younger than 30 minutes: I find no age limit.)
Side effect: if the copy is removed and the first Mac lays it anew, the native publisher also PINS it (`🔏️code/🦀️.rs:157`). A pin is never pruned and its `createdMs` becomes the floor under which no fallback code runs.

**(d)** `adopt-code` passes only the script pin: never this copy. `adopt-store` makes the boot program skip the worktree script, not a native program; the ladder may download the copy and cannot start it.

**(e)** `sealed-programs.py` stops every landing while the copy lies there, unless the sum is added to its list. The two watches of rows 19 and 20 ring and end: start them again afterwards.

## 5. What a trial must show

**T1, the gate (the one that matters).** Scratch folder only. `ENTRY` = empty entry folder, no `native/`. `STORE` = scratch store: copy A (stand-in "old" program, a small script that answers `replica self-check` with `{"ok":true}`) and copy B (another stand-in, the "unknown" one, newer `createdMs`), each with a true seal; `origins/x/attest.json` naming A. Import `gateNativeV1` and `limitsV1` from a COPY of the installed `boot.mjs` (then again from `git show d9a463a0f42:<boot>`, with its two helper files) and call `gateNativeV1(ENTRY,STORE,process.env,limitsV1(process.env))`. Read `native/repo.digest`. Cases: (1) attest fresh: A expected; (2) attest 11 minutes old: B expected; (3) A's program file unreadable: B expected; (4) live boot with a `machine.json` and the hold file: nothing fetched. No service, no network.

**T2, g1-m19 and g1-m09, when they appear, before they start or while the copy is away.** Read `entry/entry.json` (boot version and sha of `boot.mjs`), whether `entry/native/repo` exists, `entry/engine`. If `native/repo` is there: no. If not, and the boot has no hold: do not let it start while the copy lies there.

**T3, what the new program reports.** `<program> replica self-check` on a scratch copy: is `digest` empty or a source digest? If a source digest, `adopt <sum>` refuses it (row 2). The gate of row 1 does not care.

**T4, which boot each Mac has.** Compare the sha of `boot.mjs` in each `entry.json` with one that has `nativeReleaseHeldV1`. A Mac with the hold is safe from row 1. Needs mesh reads; not done.

### T1 was run (1 January, 10:18 to 10:20) -- measured

Four boot programs, each a COPY with its helper files: the installed one, `d9a463a0f42` (21 Dec), `a654c062bcc` (22 Dec), live. `bun`, empty `HOME`, stand-ins for `launchctl` and the like (none was called), scratch store and entry folders, no service, no network. A = the attested stand-in (older), B = the unknown one (newest). All four gave the same results.

| Case | Result |
|---|---|
| 1 attest fresh | A |
| 2 attest 11 minutes old | **B** |
| 3 A's file unreadable | **B** |
| 4 live boot loop, `machine.json` and hold file, no fresh attest | nothing fetched |
| 5a has `native/repo` that fails its self-check, boot loop, worktree code starts | file kept, nothing downloaded |
| 5b the same, worktree code does not start | file kept; the ladder DOWNLOADS A and B into `entry/code` and starts neither |
| 5d the same, gate called directly | says no, file kept |
| 6a 16 fresh attests for A, none for B, B newest | A |
| 6b the same, the machine's clock 15 minutes ahead | **B** |
| 6c the same, 15 minutes behind | A |
| 1e no `native/repo`, whole boot loop | script daemon starts, the gate fetches A, hands over |

So row 1 holds as read, and case 5 confirms it: a machine with a `native/repo`, even a broken one, does not get B as its program. Only a clock that runs AHEAD (more than 10 minutes) counts, not one behind. The clock was shifted by replacing `Date.now` inside the test process. Harness: `/private/tmp/claude-501/s/721204036117/scratchpad/t1/t1.mjs` (scratch, may be cleared). Not run: a real program, a real Mac, the versions the other Macs really have.

### Who runs native now (looked, 10:20) -- read from `attest.json`

No field names the engine. Used: the key order (the native writer sorts its keys) and `view`/`guards`, which the native writer sets to null (`🩺️attester/🦀️.rs:242`).

- Native, age of report in seconds: g1-m01 9, m02 3, m03 1, m06 3, m07 34, m08 16, m10 21, m11 16, m12 19, m14 17, m15 29, m16 16, m17 1, m18 23, m20 61, m21 17, m22 0, g1-server 1. Silent: g1-m13 native, 159 h.
- Script: g1-m04 (Linux, 190 h), g1-m05 (Windows, 11 h), g1-m19 (macOS, 565 h). No report: g1-m09.
- **No machine that reports now runs the script daemon.**

## 6. Ways to narrow it (not tried, not decided)
- Lay it only while the hub and at least two Macs report; their copies then stand ahead of it.
- Keep g1-m19 and g1-m09 off for the hour.
- An old `createdMs` would put it last for the gate, but the pruner would then remove it at once. Do not.

## 7. Not looked at
The installed boot and sidecar files of other Macs; the text of the sidecars each worktree holds; code outside `🦑️repo/🔨️modules` (🤝️shared-worktree, 📚️library, ⌨️cli, 🔩️native, 🔌️mcp, 💻️client, 🖥️server, 🎛️dashboard, 🚀️launcher, 🪝️hooks, 📮️agent-mesh were searched); the compiled programs themselves; guards in `W` and `FAST` that name none of the searched words; g1-m19's replica text beyond what 2.3 says.
