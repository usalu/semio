# What changes on the day the self-check passes again

29 December 2026. Read from source and from files on the hub's disk. Nothing was run, no machine was called. Paths are below `🤝️shared-worktree/` unless stated; `R` = `🔁️replica/`.

## Short answer

- **Native daemon:** the check is not part of its life. Passing it restarts nothing.
- **Script (TypeScript) daemon:** passing it is a restart, within minutes, and it does not need to have received the repair.
- So the repair is safe for the workers that must not be restarted only if each of them runs the native daemon.

## 1. Who calls the self-check

| Caller | Where | On failure | On pass |
|---|---|---|---|
| Verb `self-check` | `R⌨️command/🟦️.ts:643` (load check, then dry open, then smoke boot) | report `ok:false`, exit 1 | exit 0 with the code digest |
| Script daemon, attester: code on disk differs from the running code | `R🟦️.ts:4691-4700` (child process), `🩺️attest/🟦️.ts:1043-1058` | digest refused; refusal recorded and published; retried only for timeouts and the like | code sealed (`R🟦️.ts:4698`), then `restart` (`:4826`) |
| Script start stage (`supervisor`), any verb run through `📜️script.ts`, including the daemon | `R🛟️supervisor/🟦️.ts:316-318` (in process) | daemon: exit 70, the start program goes to sealed code; other verbs (`inProcess`, `:331`): the next sealed copy | worktree code runs |
| `newer-code`: snapshot upgrade and recovery | `R🆕️newer-code/🟦️.ts:155` (the check inside the sealed copy) | attempt fails; after the last one `exhausted`, then `adopt-store` plus receive-only restart (`:68`) | `sealed-run.json`, exit 75 (`:158`, consumed at `R🛟️supervisor/🟦️.ts:613`) |
| Relay, nightly compaction job | no own call; they are verbs of the start stage above | run older sealed code | run live's code from their next start |
| Sidecars | none found | | |
| Start program `R🥾️entry/🟨️.mjs` | never calls `selfCheckV1`; its `selfCheck…` functions ask the **binary** (`replica self-check`) | | |
| Native daemon | checks only binaries: `R🏃️daemon/🔄️update/🦀️.rs:104`, `R🏃️daemon/🛟️supervise/🦀️.rs` `check_binary`; own list of embedded texts in `R🏃️daemon/🔬️selfcheck/🦀️.rs` | binary refused | |

Admission comes before the check in the script daemon (`R🧮️operations/🟦️.ts:538`). A digest with a snapshot in the store passes at once (`🚦️canary/🟦️.ts:54`), and the native daemons put live's code there unchecked. The canary therefore does not slow this down.

Compaction: the hold is asked before any code is chosen (`R📜️script.ts:47`), so it stays held. The native `repo replica compaction --apply` does not know the hold; only the store lock stops it (`journal-compaction.md`).

## 2. The unchecked snapshots of the native daemon

`share_code` (`R🏃️daemon/🛟️supervise/🦀️.rs`): first look after 2 minutes, then every 5; seals only when no young enough snapshot exists. `publish` also **pins** every digest it shares (`R🛟️supervisor/🔏️code/🦀️.rs:157`). The pin today is `3af4f06e`, sealed 01:57 today.

| Who takes it | Condition | Restarts something? |
|---|---|---|
| Boot channel (`🟨️.mjs:236`, every 5 minutes) | first complete pin | installs only a **higher** boot number (`:214`); then yes, daemon and start stage (`:926`). Live has 57, so only machines below 57 |
| Script daemon, snapshot upgrade (`R🟦️.ts:4864`) | sealed after the daemon started, unchanged 3 min, daemon 15 min old, check of the sealed copy passes | **yes**, exit 75 |
| Script daemon, recovery from an unknown event | follow error | **yes** |
| Fallback ladder, hydration (`🟨️.mjs`, from `:1426`) | native daemon fails early and worktree code fails, or files are missing | only at a start that already failed |
| `adopt-store` order (healer or `newer-code`) | the order | **yes**, the order itself |
| Healer, `adopt-code` and `direct-restart` (`R🧷️sidecars/🚑️healer/🟨️.mjs:42`, `:295`) | peer without progress | **yes**, independent of the check. Enabled in its policy |
| Fallback floor `pinFloorV1` (`🟨️.mjs:605`) | always | no; code older than the pin never runs as fallback |
| Sealed fallback of the build sidecars | live import fails | no (local `.cache/f/k`) |
| Promotion | binaries only (`v1/native`) | the takeover restarts the native daemon, unrelated to these snapshots |

## 3. A worker whose sync is the native program

TypeScript is read there: the sidecars run from the worktree, the native daemon runs the worktree's start-program installer every hour (`R🥾️entry/🦀️.rs:161`), and relay and compaction are script verbs. None of these leads from a passing check to a restart:

- Daemon: it restarts for a new binary. What it watches in the worktree is the digest of the **Rust** sources (`🩺️attest/🧬️code/🦀️.rs:348`, `R🏃️daemon/🛡️fleet/🦀️.rs:65-82`). The `pending: waiting: no origin runs this code yet` in today's attestations is that, not the self-check.
- Sidecars: no restart on a code or check change found.
- Start program: restarts for a higher boot number, not for the check.

One way in: if the native daemon fails early, the script daemon runs instead (`🟨️.mjs:1434-1442`). Today it would end in sealed code, after the repair in live's code.

## 4. The six files

Judgement:

- **No repair of them touches the native binary.** None is embedded by Rust code and none counts in the native digest.
- **While one fault remains, no restart can come from the check.** Any five repairs are safe in that sense. A script daemon sees a new digest, checks, refuses.
- **A catalogue is not a one-file repair.** The check wants `{languages, messages}`; the five readers read the flat shape. Catalogue and reader must land as one set, or the guard, settle, courier and lost-lines code breaks. That breaks a sidecar loop at its next start, it restarts no daemon.
- `🔁️replica/🩹️pending-restores`: adding an empty `definitions` should satisfy the check and change nothing else. Not certain, not run.
- `🧩️change-group` catalogue: the rule in `agents-brief.md` to keep it flat because compaction stops there is out of date (`journal-compaction.md`, correction of 28 December 20:25: the hold and the lock are the brakes).

So keep one small fault as the latch (the `pending-restores` schema, one file, or the `not-live` catalogue) and land it last. Note that the check stops at the first fault and also runs a dry open and a smoke boot, which nobody has seen run since 24 December: there may be more.

Before the last one lands:

1. It is known for each worker that must not be restarted that its daemon is native. From the store's attestations: most report a digest of a published binary (`e13d499a`, `48ceffa6`, server `8c3af72f`). **g1-m05 is a script daemon or was until 7 hours ago** (its `pending` reads `self-check exited with 1: Export named 'sealedFileV1' …`). **m04, m19 (old record shape) and m12 report digests that match no published binary.** I do not know which nine or ten are meant.
2. For a script daemon among them, holding back its files is not enough: it takes the repaired snapshot from the store by itself. Its old edits must be dealt with first, or its daemon stopped by a person. Whether `sync: false` or a park holds off the snapshot upgrade: not certain, I did not follow it.
3. After a pass, a script daemon keeps only 2 sealed copies (`🛡️resilience/🟦️.ts`, `sealCodeV1`), with no regard to who runs from them.

## 5. The relay's vanished code

`share_code` calls `prune_keeping(root, keep=4, [started])` (`R🏃️daemon/🛟️supervise/🦀️.rs:141`; the function `R🛟️supervisor/🔏️code/🦀️.rs:119`). `started` is the digest of the **binary**, so it protects the binary's copy and nothing that a script process runs. With a seal every 30 to 70 minutes (22:56, 00:36, 01:06, 01:57), a copy lives about two to three hours.

- Likely the cause in general: **yes**.
- That it struck at 01:28: **not shown**. A prune follows a seal, and no seal of about 01:28 is on disk. The relay's process was restarted at 01:28:15, so the loss was probably noticed then and happened at an earlier seal.
- The script pruner (keep 2) has not run on the hub since 00:36: it would have removed the copy of 22:56, which is there.

Once the check passes, the relay loads live's code and no longer depends on `.cache/f/k`.

## About the sources

`d9a463a0f42` holds boot number **56**, not 57; 57 is first in `a654c062bcc` and is live's. The native supervisor of `d9a463a0f42` differs from live's in one condition (live also holds back native releases); `share_code` and the prune are the same.
