# The line "3 files of yours wait for your decision"

Status 1 January 2027, 18:45. Design, contract and 47 shared cases exist; no Rust yet. Nothing is on live.
Stage: `waiting-decisions-CONTRACT-stage` (schema with all texts, cases, independent Python model; model and cases agree).

## What the person sees, on their own Mac only

1. "3 files of yours wait for your decision"
2. "91 files of yours are not sent yet"
3. "1 private key is not sent; it is never named here"
4. "2 files of yours were joined with other versions; nothing to decide"

Each line appears only if there is something to say. Only the first counts decisions. Opened, it shows one group per cause, oldest first: the time, the files, what happened, what the person can do, and where the other version lies. Joined files show "from g1-m07" (the Mac, never a person) and where the former text lies, for 14 days.

| State of the record | Line |
|---|---|
| up to 60 s old | the number |
| up to 30 minutes | the number, "as of 4 minutes ago"; slow Macs need up to 15 minutes for a round |
| older, missing or unreadable | "Unknown whether files of yours wait ...: <reason>" |
| the sync has just started, nothing found yet | unknown, not 0 |
| entries may have been left out | "At least N"; without any decision in it, unknown |

## No command

The order asked for the command that settles the files. There is none that may be shown:

- `repo replica confirm` sends the held deletions to all Macs. By standing order the 306 on the hub are never confirmed in one go (told by `change-sets`). The sync's own sentence advises it; the dashboard does not.
- For files another Mac overtook there is no command yet. "Mine, theirs or joined" is planned in the sync.

So each group says what the person can do in words, and when to ask the repo team first. The Python model fails if a text names `replica confirm`, `--discard` or `release-set`.

## Source and boundary

View and dashboard daemon know only the `Reading` of our schema. One adapter reads three local records in `.cache/f`. To be tested: no other dashboard file names them, and the facts sent about other machines never contain the reading.

| Record | Gives | Exists |
|---|---|---|
| `health.json`, `findings` | what concerns the whole Mac: held deletions, missing folder, sending stopped | today |
| `waiting.json` | files another Mac overtook, files not sent, keys | agreed with `change-sets`, for the sync after version 26 |
| `joined.json` | joined files | the same |

**Condition for the release:** the line ships no earlier than the sync that writes `waiting.json`. Then there is no rule for older syncs, and a missing `waiting.json` means "unknown". A missing `joined.json` shows nothing, because it is only information.

Private keys are a line for information: nothing sends them, on purpose, and a made-up key in a test file counts too.

**Read leniently:** a field or list this version does not know is ignored. Never check these records against a closed schema; otherwise every field the sync adds hides the whole file. Two cases hold this.

`waiting.json` and `joined.json` are written in the agreed form but not built or run yet (`change-sets`, 18:45). `atMs` is renewed every 30 to 35 s, plus the length of a round. An entry of `joined.json` can be missing if the sync stops at the wrong moment; a wrong one cannot appear.

**Room for later:** the sync may add a third list, files being joined right now, with the line "please wait before you go on writing". It becomes a further list of the `Reading`, beside `unsent` and `joined`, and is not a decision.

## Where the number stands in `health.json`

`count` is the number of files only for deletions. For the other kinds it says how often the entry was noted.

| Kind | Files | Person? |
|---|---|---|
| `publish-paused`, `apply-quarantined`, `root-vacant` | `count`, at most 5 names | yes |
| `rebaseline-at-risk` | number in `reason` | yes, urgent: the Mac sends nothing |
| `unpublished-kept`, `held-unsent`, `old-unsent`, `clash-kept`, `set-left-out` | come from `waiting.json` | not counted here |
| `set-stuck` | | on the other Mac; not shown here |
| `stale-base-write`, `stale-put-held` | | no |
| any other | | shown by name as unrecognized |

The sync writes 8 entries at most; with 8 the line says "At least". Kinds that need the person come first and are not pushed out by others: promised by `change-sets` for `rebaseline-at-risk`, true today for the deletions.

## Needs a new native `repo`

Yes: the dashboard is part of the native program. Prepared only.

## Order

1. Rust: module `✋️waiting-decisions` with the trait, the adapter and a fake source; the same 47 cases for both.
2. Dashboard daemon: read away from its loop, with a deadline, like the fleet facts.
3. View: lines, opened group, English and German screens as fixtures. It touches `🛰️machines`, `🌐️labels` and the wire, which both fleet window stages change, so it is cut on top of them.

## State, 2 January, about 01:50

- The Rust reader is written: `waiting-decisions-CONTRACT-stage`, 12 files, sum ca53116844f9…. Only its syntax is checked (`rustfmt`, no error). It has never been compiled and no test has run.
- Only `📂️store` knows the files of the sync, behind the trait `Source`. Another sync is another implementation of that trait.
- Tests written: all 47 cases through a source in memory and through real files; a record that is no file; a needed field that is absent; no command that confirms; no other Rust file of the dashboard names `waiting.json` or `joined.json`.
- The Python model still agrees with all 47 cases.
- A needed field that is absent makes the number unknown, never smaller. A damaged row of `joined.json` is left out.
- Still to do: register the crate in the root `Cargo.toml` and `Cargo.lock`; compile and test on a worker; the daemon reads it away from its loop with a deadline; line, opened group and screens in English and German, on top of both window stages; the test that facts for other machines never contain the reading.
- `waiting-decisions-rust.py` writes the Rust files again. Of the first window stage, live has moved on only in the root `Cargo.toml` and `Cargo.lock`.
- 01:42: the crate is registered in a check-only copy, `waiting-decisions-compile-stage`; its source folder is laid at `~/.local/share/semio/waiting-decisions-compile-folder` (126 crates, 47 MB). `sh carry.sh waiting check|test <worker> <digest>` prints the command. Main allows the compile on a worker after 9:00.

## Changed by the user's word, 2 January, about 01:55

All Macs belong to one person, and the fleet settles held files itself. So:

- The reader stays. The line "N files of yours wait for your decision" goes. Instead: "the fleet settled N files, M are being joined".
- At the top stands one line only for what truly needs the user: a password, a switched-off Mac.
- "Ask the repo team" and every other request to a person goes from the texts.
- `change-sets` designs who settles and where it is recorded. Contract, cases and texts change once those fields are known; until then the stage is not for landing.

- 2 January, 10:14, g1-m10: the contract stage compiles without error (09:16, 25 s) and its 5 tests are green, among them all 47 cases from memory and from files. This holds for the record as first designed (`waiting.json`, `joined.json`), not for `settled.json` below.

### Fields designed by `change-sets`, 2 January, 02:08 (not fixed, not built; do not compile against them yet)

A fourth record `.cache/f/settled.json`; the other three stay. Rules: `who-decides-without-a-person.md`.

- `settled`, newest first, at most 200: `path, atMs, how (joined | kept | taken), former (null once the copy is gone), mine {sha256}, theirs {origin, sha256}, by (rule | session | joining)`
- `open`: `path, sinceMs, state (session | joining | closed), reason (does-not-compile | same-place | file-deleted | too-large | null), until, theirs {origin, sha256}`

For the line: N = `settled` of the last 24 hours, M = `open` without `closed`. `closed` stands in the details only. Nothing in this record asks for the user, so the top line never comes from it. `joined.json` is something else (joined at once, never held) and is not added to N.

Open for the contract: a missing `settled.json` must read as "unknown", never as 0, as for `waiting.json`.
