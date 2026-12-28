**The ban on putting native files anywhere is the ONLY protection: the programs that run today start a native file laid into the daemon's place, and a running daemon writes the store's seal for its own binary (not proven for the exact sources: treat as yes).**

# 🔏️ Condition for the next native binary ("binary 1")

## Decision of the main session, 27 December
**Binary 1 runs on NO machine: not on g1-m21 either, not as a service and not by hand, until both self-seal and self-promotion are out of its source** (change-sets writes `no-self-seal-stage`). **g1-m12 is watched too.**

**Still true after that change:** once somebody seals binary 1 by hand, a machine that gets it publishes at its next start (and, with the live source, by the recheck). So for **g1-m01, m02, m06, m13, m17, m20** (and m12) still: save and judge their work first, or add the hold of "Way 2" below.

## Do the programs that run today do the same with a native file somebody puts there?
**Yes, or treat as yes.** Read on 27 December, nothing started.

| Program | (1) writes the store's seal for its own binary | (2) promotes its binary | (3) starts or takes a file laid into the place of the binary |
|---|---|---|---|
| Native daemon: hub `b39454b6`, workers `fb1d489b` (source `e13d499a`), m16 `bffcd01e` | **Yes.** Local after 60 s, in the store after 10 min, if it runs from `<entry>/native/repo`, the store answers, syncing is on and it is not retired | Only a binary that already has a **publication record** (`v1/native/…`): after it has run healthy for some time, it marks it promoted. A file without a record: no | **Yes.** It looks at its own file every 5 s; a changed one is self-checked and the daemon restarts into it |
| How known | **not proven, treat as yes.** Source of exactly these programs not kept. Concluded from: message and setting names in all three binaries (`supervise.sealed`, `supervise.published`, `sealAfterMilliseconds`, `publishAfterMilliseconds`); the source in commit `d9a463a0f42` (21 Dec 00:17, hours before the builds); and the store holds, for each of the three, a snapshot with exactly that binary | **not proven, treat as yes** (`promote_running`, `promoted.json` in the binaries; the rule from the same source) | **not proven, treat as yes** (same source) |
| Installed start program 57 | **No** store seal of a native binary | No by itself. Only the typed command `promote` | **Yes.** At the next boot cycle it self-checks a changed binary and runs it; while the script daemon runs it tries again and switches over. It also replaces the binary with a promoted published one, and **fetches one from any sealed snapshot when none is there** |
| How known | read in the installed text (`boot.mjs`: `installV1`, `nativeEngineV1`, `gateNativeV1`, `upgradeV1`, the boot cycle) | read | read |
| m03's start program 58 | **not proven, treat as yes** | **not proven, treat as yes** | **not proven, treat as yes** (source not available here) |
| Script daemon | No: its code never names a native binary to seal | No | It does not start one itself; it takes a newer **published** one (`🟦️.ts:4115`). The start program around it starts a laid file (row "57") |
| How known | searched in the live `🟦️.ts`, which is what a script daemon runs; a machine with older files may differ | same | read |

**One limit on (1), by the live source only:** the snapshot is named after the text in `<entry>/native/repo.digest`. A file copied in by hand keeps the old name, and while the old snapshot is intact nothing new is written. `stage-native` writes the new name, so then the seal follows. Do not rely on the difference.

**What a seal does:** every later start of that binary publishes, and a start program without a native binary may fetch it.

**So: no native file of a new build goes into an entry folder, a store or a shared place.**

## It switches on, over three links

| Link | What happens | Where |
|---|---|---|
| Start | A new daemon process asks once whether the store holds a seal of its own binary. Without one it only receives. | `🏃️daemon/🦀️.rs:253`; `sealed_only: true` is set by the CLI verb `run` (`⌨️cli/…/▶️run/🦀️.rs:17`) |
| Recheck (live source only) | A silent daemon asks again every 60 s and starts to publish as soon as the seal is there. | `🏃️daemon/🦀️.rs:106-130`, `:434`, `:446`; `🏃️daemon/🧬️schema/🔣️.json:81` |
| Self-seal | A running daemon that the service started seals its own binary: locally after 60 s, **in the store after 10 minutes**. It asks only for a reachable store, syncing on and no retirement. **It does not ask whether it is silent.** | `🏃️daemon/🛟️supervise/🦀️.rs:56`, `:252-280`, `:342-344`, `:635` |

So:

- **Not sealing binary 1 by hand is no protection.** The first machine that runs it with syncing on (g1-m21 included) puts the seal in the store after 10 minutes. A silent machine that runs binary 1 also seals itself, and its recheck finds that within a minute.
- After the seal is there, every later start of binary 1 is sealed at once, without the recheck.
- After 30 healthy minutes a machine also promotes its binary, so it spreads (`🏃️daemon/🛟️supervise/🦀️.rs:370`, as `rollout-59-and-41.md` reads it).

**The installed program asks only at its start.** Its binary (hub, 21 December) holds `daemon.unsealed` but neither `daemon.sealed` nor `sealRecheckMilliseconds`. This confirms the main session's finding.

**One correction to the wording "without a restart".** A machine that takes binary 1 starts a new daemon process, so it is a start anyway. The recheck matters for a machine whose new process finds no seal yet. Removing only the recheck would not be enough.

## What then goes out
- While silent, changed paths are kept for a later try (`🔄️engine-refresh/📮️publish/🦀️.rs:295`). When the block ends they are published in the next turn.
- The hub's changes are received while silent (`🔄️engine-refresh/🛬️follow/🦀️.rs:62`). What differs and is newer than the hub's, and new files, go out. I did not prove the exact set.
- g1-m06 has a second block ("register not proven"). That starts a receive-only comparison of its own and publishes afterwards (`📮️publish/🦀️.rs:288-290`). It is a delay, not a stop.
- If the native daemon does not start, the script daemon runs. It knows no seal block and publishes.

## Which machines (attestations in the store, about 22:25)

| Machine | `publishGround` | Syncing | Age of the record |
|---|---|---|---|
| m01, m06, m17, m20 | `unsealed` | on | minutes |
| m02 | `unsealed` | off | minutes |
| m13 | `unsealed` | off | 2 days (does not answer) |

- m12 is also named `unsealed` in the 05:54 report (sync off, under repair). It is not in the list of six. Check it too.
- m05 (`register`) and m08 (receive-only marker) are silent for other reasons and were not examined here.

## Way 1: save and judge the work first
For each of the six: a complete and compared backup, then somebody decides per file what may go out. No program change. m13 does not answer, so for m13 this way cannot be finished until it returns.

## Way 2: the program does not switch on by itself
**Smallest change, in `🏃️daemon/🦀️.rs`:**

1. At the start (`:253`), before the daemon writes its first attestation: if the file `.cache/f/publish-held.json` exists, **or** the machine's last attestation in the store says `publishGround` = `unsealed`, write that file and set `replica.unsealed = true`.
2. At `:446`: do not run the recheck while that file exists.
3. A person lifts it: delete the file and restart. No automatic way.

The attestation is the right memory, because the installed program writes it (table above). It has no `publish-blocked` finding in `health.json`: that text is not in the installed binary.

- If the store cannot be read at that start, the machine cannot know. It is then unsealed anyway (no seal readable), but the recheck would free it. So write the file also when the attestation cannot be read on a machine that has one in the store. The simplest form: hold unless the last attestation could be read and said something else than `unsealed`.
- A test beside the recheck vectors (`🏃️daemon/🧪️tests/🔏️seal-recheck.json`).
- The script fallback must be handled too, or said to be accepted.

**Without any code, as an interim:** `sync-off` on the six. A paused daemon neither publishes nor receives (`🏃️daemon/🦀️.rs:81`) and does not seal itself (`:635`). It saves nothing and judges nothing, and nobody may run `sync-on` there. Sending this to the machines needs the user's yes.

## Not checked
- Whether binary 1 reaches these six at all without a promotion (the hold does not stop the installed programs, see `rollout-59-and-41.md`).
- Why two machines that were started anew stayed silent. The store holds a seal for the workers' binary `fb1d489b` since 21 December; I do not know which binary those two run.
- No test was run; binary 1 was not built.

## Added 27 December, 22:49

- **The repair is written, not compiled:** `no-self-seal-stage` (change-sets, 18 files, text `no-self-seal.md` in its ticket). It must hold BOTH halves: no self-sealing, and a silent machine stays silent until a person switches it on, also after a person has sealed binary 1. Lean-builds checks this when it compiles it with held-base and `mcp-cache-disk-stage`. `promote-hold-stage` is contained and is not added on top.
- **How a person lifts the silence:** set `held` to `false` in `.cache/f/publish-silence.json`. Deleting the file and restarting does not lift it, because the last attestation still says `unsealed` (change-sets, by reading).
- **Live's source already asks the hold `native` before the promotion after 30 minutes; the installed program does not.** The sealing asked nobody in either.
- **Further fault to repair:** the running program restarts into any file that lies in its place. It should take only a file whose checksum a person has released.
- **What changes with it for memory (28 December):** the installed program (generation `f13dd8e5…`, built 22 December, 08:12) keeps the predicted peaks of crates flat in `cargo-peak-hints/`; the source uses folders by kind since 23 December, 04:03. With binary 1 the list starts EMPTY: until it is filled again, unknown units are sized by the defaults. Not for the first run on a machine with 16 GB beside other heavy work.
- **Rust work that waits for this binary (memory):** `native-holder-measure-stage` (3 Rust files: the native gate counts an unmeasured grant by its process tree, as the TypeScript gate does since 24 December); a careful value for link steps nobody measured yet (`🛰️broker`, guessed today from the lines of the test's own source); the whole `.cargo/config.toml`, comments included, counts as an input of the native receipts (`🧾️receipts/🦀️.rs:411`).
