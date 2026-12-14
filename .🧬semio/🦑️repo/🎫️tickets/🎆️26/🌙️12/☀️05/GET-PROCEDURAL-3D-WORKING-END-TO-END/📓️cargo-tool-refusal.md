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

## Follow-up: nested `repo cargo test` refused in actor-typegen

- Reproduced with the composition command (log `rep1`, scratchpad). The nested child (`SEMIO_REPO_BINARY` unset, so `repo` on `PATH`, which is the same stable dispatcher) printed the generic text again. The dispatcher runs the generation named by `current.json`; at that time it was `301b34a8`, built from a source tree older than the reason recording (`preparationUnreasoned`, `probeNotAdmitted` and `invocationUnclaimed` are absent from its bytes). It therefore refused in `prepare` without a recorded reason. No nested-environment difference was involved: the direct and the nested call differ only in that the nested one runs under the generated-source producers, which made them go through the older code path.
- Install state, not a code bug. A later generation (`7731c478`) carried the reasons. Meanwhile another edit moved the Cargo contract, and that binary then printed a precise message: "the installed repo is older than the checkout's Cargo contract; reinstall it with `repo run repo-mcp:install`".
- Fix: ran `repo run repo-mcp:install`, which activated `73ca35b3...`. No source change was needed; the reason is printed by the installed binary.
- Verification: the reproduction command now passes actor-typegen, prints "building in lane p78153 (new)", waits for capacity, is admitted ("admitted cargo with 2 of 3 job(s)") and reaches the compile. I interrupted it there (free disk stayed above 39 GiB).
- A transient failure of the `ui-contract` producer (missing `⚛️replace/🟦️.ts` import in the publication module) came from another agent's unfinished edit and cleared by itself.
- Whenever a contract or cargo source changes, the installed binary goes stale. Reinstall with `repo run repo-mcp:install` then.

## Follow-up: `workspaceUnprepared` on every `repo cargo`

- Installed generation was `73ca35b3` (built 15:11), which still masked the inner reason with the outer `workspaceUnprepared`. The source already keeps the innermost reason (`deny` uses `get_or_insert_with`, test `the_innermost_refusal_wins_and_a_cleared_record_cannot_leak` in the host-capacity `🏃️run/🦀️.rs`), so requirement 3 needed no further code; only the installed binary was behind.
- Inner classification: every declaration the namespace check pins matches the embedded copy of that binary by digest except one. The dependency-consumers schema (`📦️dependencies/🔗️consumers/🧬️schema/🔣️.json`) was edited at 15:19, after the binary was built (a new `Sweep` definition). I could not run the old binary's classifier, so I did not observe the recorded inner reason itself (`workspaceDrifted` is the only reason a digest mismatch of a declaration produces); `node_modules` points at a valid generation in the right store.
- Re-installing the current source failed in the build: `Counting compiler input .../semio-framework-repo-launcher-workspaces/.../out/ns.rs would exceed the source limit (369932/262144 bytes)`. The generated namespace metadata embedded each pinned declaration in full (175 KB `install.json`, 87 KB native schema), twice with the schema.
- Fix (code): `🚀️launcher/📦️workspaces/🏭️metadata/🦀️.rs` now embeds only the pinned subtrees of each declaration (`projection`), exactly what `compatible` compares; the digest still covers the whole file. Test added in `🚀️launcher/📦️workspaces/🦀️.rs`: `embedded_declarations_keep_only_their_pinned_subtrees_and_stay_compatible` (size below 128 KiB, projection is idempotent, `compatible` accepts the embedded source). I tried raising the crate's `rust-source-boundary` first; it cannot exceed the global ceiling, so I reverted it. I could not run the new test: `repo test-rust` hung while `repo cargo` was refused.
- Fix (install): `repo run repo-mcp:install` now activated `34fecdbc…`.
- Verification: `repo cargo --store=shared --configuration=prototype -- metadata --format-version 1 --no-deps` prints JSON.
