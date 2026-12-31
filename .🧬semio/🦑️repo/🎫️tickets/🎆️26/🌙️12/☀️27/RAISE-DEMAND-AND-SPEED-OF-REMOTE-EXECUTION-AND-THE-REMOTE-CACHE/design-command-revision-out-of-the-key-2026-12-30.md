# 🔑️ Design: `commandRevision` and the key of a project record (30 December 2026)

Reading only. No test, no graph read, no machine asked. Read: sources on the hub, round heads in `.cache/f/owner-pool-waves`, two stored tool closures in `.cache/f/owner-pool-closures` (brotli, decompressed with a local script).

Paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`; `inference/` means `🏗️build/🕸️graph/📥️inference/`.

## Verdict: the premise does not hold

`commandRevision` contains no file contents. No change of a command file moves it. `74234e98` to `a4c135c3` is a difference between two kinds of read, not a change on live.

**Measured**

| value | what it is | rounds | `late` in the head |
|---|---|---|---|
| `74234e98afe7…` | exactly `sha256("null")`: the read computed no command inputs | 19:55, 19:59, 22:08 (other machines) | false |
| `a4c135c3a557…` | exactly `sha256(JSON.stringify(sha256('{"fn":"native-command"}')))`: a constant of the recipe | 21:04, 21:12 (hub) | true |

- `inference/📦️project-nodes/🟨️.mjs:708`: `late` is a whole read with owner observers (`snapshot` and `onOwnerObservations`).
- `:713`: command inputs are computed only without `ownerAdmission` (and with a `Cargo.toml` among the files), else `undefined`.
- `:715`: `sha256(JSON.stringify(handle.key ?? commandInputs ?? null))`. In a late read `commandInputs` is a handle whose key is the digest of the recipe alone (`inference/🧭️script-inputs/🟨️.mjs:1427`, `:2369`).
- In the third kind (plain list, neither late nor admission) the value hashes the list: references, `@iarna/toml`, environment names, version commands. Also no file contents. Computed here as `65b0f4fd`; no round on disk has it.

**Correction of `why-the-hit-rate-fell-2026-12-30.md`, section 3**: the two values are two publishers' read kinds. The re-making after 20:40 is real, its cause is not this field and is **not known**.

## 1. The files of the closure

Declared in `inference/🧭️script-inputs/🔌️provider-closures/🔣️.json`: `cargo-command` = import walk of `⚡️caching/🦀️cargo/📜️script.ts`, `native-toolchain` = `⚡️caching/🦀️cargo/🏃️execution/📜️script.ts`, `rustfmt.toml`, `bunfig.toml`, `tsconfig.json`; both in the `native` view.

**Measured** (stored entries of the hub, 20:55 and 21:32):

| closure | files | repo library | `🏃️process/📦️artifacts/🏗️native-build` | elsewhere |
|---|---|---|---|---|
| `cargo-command` | 4,140 | 2,280 | 349 (206 of them `💾️storage`) | 1,511 |
| `native-toolchain` | 4 | 1 | 0 | 3 |

Repo library, largest: `🏗️build/🕸️graph` 339, `⚡️caching/🚀️bootstrap` 228, `⚡️caching/🦀️cargo` 207, `🏗️build/🚉️land` 90, `🔧️tools` 78, `📸️snapshot` 75, `🎛️commands/🛠️dev` 65, `⚡️caching/📦️artifacts` 53, `🏗️build/🗄️cas` 47. Elsewhere includes `🖱️ui` 104, `🎭️actor` 49, `🎠️kernel` 48, the hub's sources and a Storybook module. Full list: rerun the dump on the stored entry.

29 files of the closure carry a modification time between 19:59 and 21:04 (admission, storage claim and cleanup of native-build at 20:09 to 20:10; unit-cache lock, vite cache, commands, graph load, scheduler receipts later). This is a lower bound: a file written again later shows only the later time. None of them "did it": see the verdict.

## 2. What a project record takes from the command

References only. `toolReferencesV1` (`script-inputs/🟨️.mjs:160`) gives `{input:"toolClosure:cargo-command:native", projects:[providers project]}`; `nativeCommandInputs` (`:1145`) adds names of environment variables and version commands. `cargoTargets` (`inference/🧩️component-targets/🟨️.mjs:69-75`) puts that list into the target's inputs.

- The fleet key of a record is `[record stamp, null, [head…, root, project JSON, selection]]` (`🏗️build/🪪️graph-state/📦️project-records/🟦️.ts:89`, `project-nodes/🟨️.mjs:368`). So naming the command by recipe is **already the design**.
- **Who notices a changed command file** (inferred from the code, not tried): the task hash. The providers project holds the closure's files as the named input; the hasher reads them at run time. A changed import list changes the rows of the stored closure entry, which is derived again under the same key, and the providers project's record with it.
- So a stale record from a changed file is not possible by this path: the record never held anything from the file.
- One thing to check, not shown to be wrong: under `ownerAdmission`, `cargoTargets` starts from `commandInputs ??= []`; the assembly (`inference/🧱️project-assembly/🟨️.mjs:412`) adds `nativeTargetCommandInputs`, which computes the fallback itself. A test should prove that every Rust target of a selected read names both tool closures.

## 3. A row, like the generator contracts?

No. The contracts became a row because records read different parts of them. Every Rust project names the whole command, so a row with the closure's digest would make all of them stale at the same moment. A reference resolved by the task hash avoids it, and that is what is there.

## 4. The smallest clean change

**For the key: none.** Making `commandRevision` equal across read kinds (`project-nodes/🟨️.mjs:715`) would gain almost nothing: late records carry `referencesMarker` (`📜️contract-reads/🟨️.mjs:116`), and admission and whole reads differ in the selection part of the key.

**Worth doing instead: narrow `cargo-command`.** It decides task hashes: today an edit of any of 4,140 files changes the hash of every Rust task (inferred from the named input).

- `⚡️caching/🦀️cargo/📜️script.ts:8` imports `RustUnitScript` from `📦️units/🧪️tests/🔬️script-commands/🟦️.ts`, and `:11` registers it as `unit` next to `native` and `relay`. Move `unit` to its own tool script (own entry in `provider-closures/🔣️.json`), so the driver imports only what assembles a Cargo call. That this import is the main way into the 4,140 is **inferred**; trace the import paths first.
- Red cases (beside `provider-closures/🧪️tests`):
  1. the walk of `cargo-command` holds no file of `🧪️tests`, `🚉️land`, `🖱️ui`, the hub or Storybook (red today);
  2. an edit of such a file leaves the task hash of a Rust target unchanged (red today);
  3. an edit of the module that assembles the Cargo arguments, of `rustfmt.toml`, or of the execution script changes it (guard);
  4. a new environment name or version command in the toolchain policy makes plain-read records miss (guard);
  5. a late record resolves the reference with the taker's own list: a taker with another command file gets another task hash for the same record (guard: no old record accepted wrongly);
  6. a Rust target of a selected read names both tool closures (guard, see 2).

## 5. What does not belong, and where the exclusions are

Excluded today:
- `inference/🧭️script-inputs/👓️walk-views/🔣️.json`: recipes and views; `native` leaves out the scheduling files.
- The list itself: the scheduling domains behind `buildSchedulingPrefixesV1` (`🏗️build/📥️source/🔏️closure/🗓️scheduling/🟦️.ts`), mirrored as `schedulingSourceExclusions` in `🏗️build/🔣️policy.json` (53 patterns). The `native` view takes `native-build` back in.
- `presentationResources` in `🏗️build/🔣️policy.json`: one progress schema.

Cannot change what Cargo is asked to do (**inferred from their place, not proven file by file**): `🧪️tests`, `🏗️build/🚉️land`, `🧺️fleet-collect`, `🧹️cache-gc`, `🩺️preflight`, `🔬️typecheck`, `🎛️commands/🛠️dev`, `⚡️caching/🌐️vite` and `🧹️pruning`, `🖱️ui`, `🎭️actor`, `🎠️kernel`, the hub, Storybook. In `native-build`, `💾️storage` (206), `🔒️lease`, `🎟️admission` and `📖️texts` are candidates, but the view keeps the whole folder on purpose; split the argument assembly from them before excluding any.

## Open: what made the fleet derive records again

- Not `commandRevision`, not `registryDigest` (equal in all five rounds).
- The record identity differs in every round; it is not part of the fleet key.
- Candidates, none shown: `assemblyAuthority` (for pipeline projects it holds `componentRoots` of the whole workspace, `inference/🔎️owner-discovery/🟨️.mjs:227`; for Rust the list of dependency roots), a late whole read that was the first to store records of its kind, or closure entries written again under their own keys.
- The 43,000 "never seen" misses of that hour are probably mostly not records at all: the graph server's poll for requests of 22 machines counts about 14,000 misses an hour on the hub (measured earlier this evening), close to the hub's own 14,785 (**inferred**). The fix is the unlanded stage `waiting-questions-are-no-misses-stage`.
- To settle it: compare `head` of one project's record from before 20:40 with one from after.
