# 🧳️ Where `cargo carried` writes on the worker

30 December 2026, 21:11. Read from live code, nothing run. Below `🚀️offload/🛰️remote-operation/` unless named otherwise.

| What | Place on the worker | Source |
|---|---|---|
| Carried source tree, state, lock, log | `<checkout>/.cache/f/w/0/` | `👷️worker/🟦️.ts:127`, `🧳️carried-source/🧬️schema/🔣️.json` (`lane.directory` = `f/w/0`) |
| Build output | `<checkout>/.cache/b/r/m/u/l/…` by the default of the checkout; the folder that `--fresh-lane` picks was not traced to the end | `.cargo/config.toml:10-11` |
| Files of the checkout | read only: an equal file is cloned into the lane, then hashed there | `🧳️carried-source/📥️receive/🟦️.ts`, `copyFile(donor,path,COPYFILE_FICLONE)` |
| `Cargo.lock` | not written, `--locked`; the manifest is the one in the lane | `🧳️carried-source/🟦️.ts:104` |

- **Not outside the checkout folder.** Everything lies in `.cache` below it. `.cache` is ignored by git (`.gitignore:506`) and in the replica's lists of protected folders. Unsent files do not lie there.
- **The program starts with the live checkout as its working folder** (`👷️worker/🟦️.ts:131,136`: `cwd` is `input.root` when there is no snapshot). There is no sandbox around it in this code.
- **Build scripts:** live has 8 `build.rs`; 3 write, all three to `OUT_DIR`. The carried set may bring others; not checked.
- **Macro libraries** run during a check as well and could write anywhere; not checked.
- **One call is one request** (the source is a field of the request). The upload of the folder comes before it and may take up to 30 minutes, so the first portion must name a source that is already sent, by its digest.

## Decisions of the main session (about 21:11)

- `.cache` below the checkout is accepted as the working area, and so are finished units in g1-m22's shared build store. One compile job at a time.
- The mark opens for a portion only after change-sets has shown, for the crates of that portion and their dependencies in the set: (1) no build script and no macro library of ours writes anywhere but Cargo's output folder, and external packages have the versions of live's locks; (2) store units are keyed by their inputs, are not replaced by different content, and the call starts no clean-up.
- After each portion the counts of unsent and set-aside files are compared; a difference stops everything. Final stop: sync process changed, memory not calm, disk below 12 GiB.

## Stop rule after each portion (main session, about 21:27; replaces "the counts must not differ")

- Strict, any difference stops for good: the known unsent files by name, size and time; process id and start of the sync.
- New set-aside rounds are listed with path, time and origin. Each must be explained by an arriving change from another machine for the same path, otherwise stop. Reason: the number rose from 4530 to 4531 between 21:13:56 and 21:16:21 with nothing of ours running.
- No portion starts until change-sets has named the 19 of 3,360 known unsent files it did not find, and why.
- Of the 28 texts found nowhere on the hub, 24 are saved; 4 old `Cargo.lock` texts stay on g1-m22 with path and sum noted.
- Accepted: beyond a bound the store drops the oldest variant of a key; the store's ordinary collector may start.
- With these points written down the small set may start without a further word.
