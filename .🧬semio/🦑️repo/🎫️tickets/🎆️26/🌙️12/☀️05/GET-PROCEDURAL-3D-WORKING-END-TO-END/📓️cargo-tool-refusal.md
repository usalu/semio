# Cargo Tool Refusal

## Symptom

Every `repo cargo` call printed the generic "Repository Cargo cannot start natively: the registered Cargo tool, the launcher, the registry or the working directory was refused before any capacity decision."

## Findings

- The tool registry JSON and the launcher registry JSON are byte-identical to the copies embedded in every generation. The cargo tool resolves to `~/.local/bin/cargo`, which works. None of these caused the refusal.
- The checks in `prepare` (`tools/exec/🦀️.rs`) call `deny(reason)`, which records a bilingual reason. `unadmitted()` in `cargo/🦀️.rs` prints that reason. Only the generation active at the time (`c19c9426`, built 13:06, also `4a69bd08`) lacked this reason recording. It printed the generic `UNADMITTED` text.
- The generation built at 14:22 (`301b34a8`, from `.cache`-side `.🧬semio/🦑️repo/⚡️cache/🗃️bin/prototype/repo/repo`) and `434f6203` run the same `metadata` command correctly. The older generations `6f3569bf`, `8599ac1b` and `f7f57c5b` print a precise reason (capacity policy contract). The failure was therefore a stale active binary, and the fixed build had already been compiled and published to `g/` but never activated.
- Activation failed. `repo run repo-mcp:install` ended with "Repository installation unavailable: No such file or directory". The stable entry `~/.local/bin/repo` (sha256 `d74f06a1...`) is a frozen dispatcher. `dispatch-native.json` names its own generation `d2645c4b...` and `install_generation` calls `store.pair(...)` on it before activating. The generation cleanup removed `g/d2645c4b...`, so the install aborted at that point and `current.json` stayed on `c19c9426`.

## Cause

The old-generation cleanup deleted the generation that `dispatch-native.json` (the dispatcher marker) references. That broke every `repo-mcp:install`, so the fixed build could not be activated and the stale generation kept refusing Cargo.

## Fix

1. Restored `g/d2645c4b...` as a byte copy of `~/.local/bin/repo` (digest matches the marker) with a `pair.json` in the managed format, staged then renamed into place.
2. Ran `repo run repo-mcp:install`. It activated `301b34a8...` (frontend `08dff241...`).
3. Verified: `repo cargo --store=shared --configuration=prototype -- metadata --format-version 1 --no-deps` prints the JSON.

## Precise reasons

The current source already records and prints one reason per refusing check (`refusals.json`, `deny(...)`, `unadmitted()`, including `preparationUnreasoned`), and the activated generation includes it. No code change was needed.

## Rule for cleanup

Never delete a generation named by `dispatch-native.json`, `dispatch.json`, `dispatch-pending.json` or `current.json` under `~/.local/share/semio/repo`. Only the generation directories that none of these four files name may be retired.
