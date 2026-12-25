# Next `repo` binary: rollout preparation (2026-12-23)

Read-only work on the hub. Nothing built, released or touched on a worker.

## 1. Why macOS shows permission windows
**The "ad hoc signatures" guess is out of date for the hub.** Since 17 December every macOS program of the repo is signed with a certificate made on the machine itself (`🏡️resident/🔐️consent/🔏️identity`). On the hub, launcher, native `repo`, dispatcher, `SemioFleetHost.app` and `SemioWorkerStatus.app` carry the same certificate and a requirement `identifier "tech.semio.…" and certificate leaf = H"e38e2bd3…"`. Apple's [TN3127](https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements): macOS remembers a permission by exactly this designated requirement; ad hoc code changes it with every build.

`SemioFleetHost` is the answer already half built: launchd starts it, it starts the job, macOS judges the job against the host. **A host that never changes means a new `repo` should raise no new file window.** That is not proven on a worker.

Likely sources of windows that remain (**none proven on a worker**):

| Cause | Evidence |
|---|---|
| The one grant for the new identity was never given | g1-m11 and g1-m21 record `consent-pending` in their readiness history; none had been approved on the night of 22 Dec |
| Two signers on a worker: the launcher is signed with the worker's certificate, the distributed `repo` keeps the hub's (adoption does not re-sign; read from code). Same identifier, two requirements | matters when that binary answers for itself, e.g. a detached process whose parent ended |
| worker-status does not run under the host | the hub's installed agent starts `/usr/local/bin/repo` directly; current code would keep the host, check after reinstall |
| **Local Network** permission (macOS 15 and later), separate from files | [TN3179](https://developer.apple.com/documentation/technotes/tn3179-understanding-local-network-privacy): launch agents are not exempt; tracked by signature and by the program's build UUID; Apple asks for an Apple-issued identity |

The firewall is off on the hub, so no firewall windows there (workers not checked).

**Signing choices**
| Choice | Needs | Exposes |
|---|---|---|
| Keep the per-machine self-made certificate (recommended first) | nothing new; no trust setting | any program running as the user can read the keychain password file and sign something that inherits the Documents grant (true today) |
| Apple Developer membership (yearly fee) | the user's account; key on the hub; workers only verify | a leaked key signs for all Macs; revocable. Apple's recommendation, and the only documented safe choice for Local Network |
| One self-made certificate copied to all Macs | copying a private key | one leak affects all Macs; not recommended |
| Device management (grant without clicks) | enrolling every Mac | cannot grant Screen Recording or Local Network; not worth it |

**Can the next round be the last?** Probably, if the host is the only program macOS ever asks about. Proof needed on the first worker: grant once, install a second build with different bytes, see no window.

## 2. Order and way back
**Before any release**
1. A new signed "green" binary from current source. The newest receipt is still `be2ef157`, which the rollout log calls withdrawn; a released worker would adopt it. The hub's last self-reinstall (22 Dec 09:59) failed.
2. `repo-cli` and `repo-cache-custody` compiled on 23 Dec 08:23; every part added since must compile.
3. worker-status under the host; the way back and the rehearsal (section 3) built.

**Order:** hub (run a day) → one healthy sync-on Mac with RustDesk → four Macs → the rest. Per machine, by adding its name to `released` in `✋️holds/🔣️holds.json` through a landing: `native`, then `fleet-host`, then `worker-status`. `self-reinstall` stays held until all are through (its reason is daemon freezes).

**Way back (does not exist yet).** A new hold does not downgrade. The previous generation on a machine is removed once nothing names it. So: copy the running generation aside before release; a new closed mesh verb `binary-rollback` rewrites `current.json` and `dispatch-native.json` to it, holds the machine again and restarts the daemon. It must be JavaScript and shell, so it works when the new binary does not. One minute is the target, to be measured on the hub. It restarts a daemon, which agents may not do today: the user's OK is needed.

**Protected machines** (m03, m06, m13 Mac; m04 Linux; m05 Windows): sync is off, so they get neither code nor releases. Before they join: unpublished work published or set aside (the hub copy of g1-m03 lacks 558 files of one class), m03's crash-looping build agent looked at, then the user switches sync on.

## 3. What the user does per Mac
At the screen, or over RustDesk if it already has Screen Recording and Accessibility:
1. Click **Allow** on each window, or System Settings → Privacy & Security → **Files & Folders** → Semio Fleet Host: Documents Folder and, where the store is on the network, Network Volumes.
2. Privacy & Security → **Local Network** → switch on what is listed for Semio.
3. Never Full Disk Access.

About 2 to 3 minutes per Mac and 45 minutes for 15 Macs; an estimate, nothing measured.

**All windows at once:** yes, with a small script run right after install that lets every program touch Documents, the network store and another machine once, and stays running until answered (macOS shows no Local Network window for a process that exits at once).

## 4. Must be in, can follow
**Must be in the first round:** a compiling green binary, the host path for every job including the status app, the way back, the rehearsal, readiness to show "waiting for a click". **Everything else can follow**, once the two-builds proof holds: then a later binary costs no visit. If it fails, decide on the Apple identity before the wide round, so that the parts are collected into one binary.

| Part | Owner | State | First round |
|---|---|---|---|
| Green binary and hub promotion | install A rollout / coordinator to name | open | must |
| Signature check on one worker (`codesign -d -r-`) | remote-access | not done, needs OK | must |
| worker-status under `SemioFleetHost` | status-bar session (proposed) | open | must |
| `binary-rollback` verb and kept generation | remote-access (proposed) | not built | must |
| Permission rehearsal | remote-access (proposed) | not built | must |
| Status app (menu bar client) | status-bar session | stage held | must (its window) |
| History paths, pack check | recovery | staged | follows |
| Change groups, engine part | health | staged | follows |
| Native grant measuring: holders never sample memory, so it is charged twice (`🏃️run/🦀️.rs`) | health | open | follows |
| Smaller replica daemon (2.3 to 3.5 GB per worker now; `worker-memory-cuts-2026-12-23.md`) | health | to be built after change groups | follows |
| 256 MB fsmonitor bound, missing in the running binary | health | covered by a TypeScript stage | not needed in the binary round |
| `repo land status`, fleet-status rows | slots | staged | follows |
| Rust twins of remote access | remote-access | queued, not compiled | follows |
| `repo dashboard web` and `tui` from g1-m03 | status-bar session | being brought over in layers | follows |

"Staged" means a stage folder exists; landing state not checked.

## Built (stages, nothing released)
`~/.local/share/semio/binary-rollout-stage`, on top of `remote-access-stage`; type check of both together 0 errors, way-back and mesh tests 94, holds and selection 13. Rust twins not compiled.

- **Way back:** gate verbs `binary-keep`, `binary-status`, `binary-rollback`, `binary-unpin` (module `🕸️mesh/🔙️binary`, no `repo` binary involved). Keeps both activation records, the generation folders they name and the dispatcher in `~/.local/share/semio/repo-kept`; restores by rename; pins the machine so no automatic step installs another binary; restarts the replica daemon only on a released machine. Tested on scratch installations with a dispatcher that does not start. **Not yet proven on the hub.**
- **Rehearsal:** `binary-rehearse` starts a one-shot job under `SemioFleetHost` that touches Documents, the network store and another machine at once and waits up to 4 h; the result is in `binary-status`. Never Full Disk Access.
- **Signatures:** `binary-status` reports each program's requirement and each agent's first program. Run read-only on the hub: all five programs certificate-signed with `e38e2bd3…`; replica, relay, compact start under the host; **worker-status starts `repo` directly, the mesh starts `sh`**.
- **Withdrawn binary:** selection now excludes `be2ef157` by name (`withdrawnBinaries`).

**Two signers: proposal.** Let the host be the only program macOS holds responsible, on every agent. Do not re-sign at adoption: it changes the bytes the release receipt names, so the generation check refuses it. Program paths change with every generation as well, one more reason why the versioned `repo` should never answer for itself. Open: the mesh agent (`sh`); putting it under the host needs a fallback so a missing host cannot cut remote access. Not built.

**worker-status on the hub.** The status-bar session confirmed that its stage leaves the agent definition alone, so a full `worker-status install` would start it under the host (its `client` command would not). Nobody has reinstalled it; this can raise a permission window and needs the coordinator or the user.

**One host, 24 Dec.** In source, fleet-host and worker-status already share `SemioFleetHost`; release both holds in the same round and reinstall worker-status. The remaining outsider was the mesh agent: `mesh-host-stage` (on `binary-rollout-stage`) starts it under the host where the `fleet-host` hold is released and the host is installed, with a plain `sh` fallback if the host is missing or fails. Unproven on a real Mac: that macOS holds the host responsible after the `exec`; check on g1-m20 before release.

**Contract facts, 24 Dec.** `contract-facts-stage` (on `binary-rollout-stage`): data such as `adapterScope` is no longer compared, and a difference is judged per command. Python and bun tests pass, type check of all four stages together 0 errors, Rust not compiled. Until the fleet runs the new binary, edits of the seven contract files are held. Order, landing rule and crates: `next-binary-rust-parts-2026-12-24.md`. Date given: 27 December for a green binary on the hub (26 if the first compiles are clean).

**Green binary.** The hub's self-reinstall of 22 Dec 09:59 stopped in the release preflight: `process.source.unresolved-module` for module `active` of `📜️run-record/🦀️.rs`; the file `active.rs` exists now. `repo-cli` and `repo-cache-custody` compiled on 23 Dec 08:23. Still to compile: the Rust parts of history paths, pack check, change groups, remote access and receive-only.

**Order to prove the way back:** land both stages, `binary-keep` on the hub, promote the new binary, `binary-rollback`, measure the time, `binary-unpin`, promote again.

## Questions for the user (through the coordinator, 2026-12-23)
1. Did the hub show a permission window after the new binary of 22 December 08:12? (No is a first sign the signing works.)
2. Do you have, or want, an Apple Developer membership?
3. May an agent read the signatures on one worker (read-only)?
4. May the rollback restart the daemon on a released machine?
5. When can you spend about 45 minutes clicking through the Macs?
