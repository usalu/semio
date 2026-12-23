# 🧠️ Why the raster test crates need so much memory to build (2026-12-23)

Status: the goal is **not** reached, and the proposed fix failed its proof. Symbol names make the link inputs more than twice as large as needed, but shortening them lowers the linker's peak by only about 30 %. **Do not roll out the patches for memory's sake.**

## What the peak is

The build tool records the peak of the largest process in a unit's process tree (`.cache/b/r/m/build-telemetry/units-darwin-arm64.jsonl`). A test unit's tree contains `rustc` and the linker.

| Unit (test profile) | Peak | Wall |
|---|---|---|
| `raster-io-tests` | 5.82 GiB | 24 s |
| `raster-io-tests`, `check` (no codegen, no link) | 0.35 GiB | < 1 s |
| `raster-editor-wire-tests` | 5.66 GiB | 48 s |
| `raster-flatten-tests` (19 lines) | 4.41 GiB | 2 s |
| `raster-editor-assembly` (416 lines) | 4.11 GiB | 4 s |

So the peak does not follow the size of the test crate. The 2026-12-15 audit (`raster-top-crate-compile-memory-2026-12-15.md`) measured with `-Z time-passes` that `rustc` needs 1.25 GB and the linker the rest, on another test crate. For `raster-io-tests` today the linker is **inferred**, not measured.

## Cause (measured): symbol names

Mach-O sections summed over the newest rlib of each of the 1031 packages of one test lane (`tests-memory-link/obj.py`):

| Part | Size |
|---|---|
| symbol name strings | 3984 MB |
| archive members that are not objects (symbol index, metadata) | 2052 MB |
| machine code | 1166 MB |
| relocations | 445 MB |
| DWARF | 323 MB |

The toolchain mangles with `v0` by default, which writes out every generic argument. In `semio-plugin-actor-input-decoder` the names average 507 characters: 135 MB of names for 42 MB of code. Each test program links over these names again.

The closure of the `raster-io-tests` program (426 rlibs, rebuilt from the symbols of the existing program with `pick.py`) is 3.61 GiB. With every name above 80 characters replaced by a digest (`shorten.py`, `link.py`) it is 1.50 GiB.

## Hypotheses

- **Every test crate builds the generic app again**: not the main cause. A 19-line test crate already peaks at 4.41 GiB. Debug builds share generic instances across crates (`share-generics` is on at opt-level 0). Instantiations were not counted with `-Z dump-mono-stats`: the build that carried the flag was stopped before it reached the test crate.
- **`const` checks over all mutation variants**: not the cause. They are evaluated when `raster-mutations` compiles; its `check` peak went from 0.56 GiB (1793 lines) to 0.66 GiB (2086 lines) while variants were added.
- **Large inline fixtures or `match`**: ruled out by the `check` peak of 0.35 GiB as far as the front end goes.
- **Debug info**: a small share of the link inputs, and third-party crates already carry none.

## The proof (relinks of existing rlibs, `/usr/bin/time -l` on `ld` itself)

A relink is an executable with an empty `main`, handed rlibs the way `rustc` hands them over (all of the closure, `-dead_strip`), once as they are and once with digest names.

| Link | Inputs | Peak resident | Peak footprint |
|---|---|---|---|
| 66 rlibs, original names | 0.71 GiB | 0.84 GiB | 0.34 GiB |
| the same 66, digest names | 0.31 GiB | 0.58 GiB (-31 %) | 0.34 GiB (same) |
| `raster-examples` closure (618), digest names | 0.91 GiB | 1.94 GiB | 1.13 GiB |
| `raster-examples` test unit as built, original names (telemetry) | 2.1 GiB | 2.65 GiB (-27 % to the row above) | not recorded |

- The build tool records resident size, which includes the mapped pages of the input files. Shorter names shrink those, not the linker's own memory.
- Taken to `raster-io-tests` (5.82 GiB), a cut of 27 to 31 % leaves about 4 GiB. That is an estimate; its own closure was not relinked (the host would not grant the memory).
- Limits: these links load no archive members, because nothing refers to them. A test program that pulls hundreds of thousands of symbols was not relinked, so the footprint there is unknown. The full `raster-examples` closure with original names was refused twice for lack of host memory, and its lane was collected afterwards.

So the patches are a real but small gain (and less disk per closure), at the price of a full rebuild and digest names in backtraces.

## What would reach the goal (not done)

The linker pays for every rlib of the dependency closure, used or not: the `raster-examples` test has no test and still peaks at 2.65 GiB. So the closure has to shrink. In one test lane the stdio artifacts are 5.4 of 8.5 GiB of rlibs, and the 2026-12-15 audit traced them to `raster-io`. Next step: split the import and export bridges from what the editor and the tests need, and count the closure of each test crate before and after. Whether `raster-io-tests` can then get under 1.5 GiB is open.

## `raster-model` (2.6 to 3.2 GB)

It is not `rustc` on the library. The telemetry shows three different units under this name: `check` 0.62 GiB, the rlib build at most 1.11 GiB (108 MB output), and the test program 2.6 to 2.71 GiB (profile `dev`, no output recorded), which is compile plus link of the in-crate tests. The last has the same shape as `raster-examples` (rlib 0.4 GiB, empty test program 2.65 GiB), so it is the link again. Inferred from these rows; `-Z time-passes` was not run.

## Decision (coordinator, 2026-12-23): both patches are rejected

`tests-memory.patch` and `tests-memory-raster-only.patch` are **not** rolled out. Reason: the flag lowers the linker's peak by about 30 % only, which does not reach 1.5 GB, at the price of a full rebuild and unreadable function names in backtraces. The patches stay as a record. The rollout order below is kept for reference only.

## The patches: `tests-memory.patch`

- `.cargo/config.toml`: `-C symbol-mangling-version=hashed -Z unstable-options` for native builds (`[build]` and the Linux GNU entry). The wasm entries are unchanged.
- Compiler flag admission schema: `symbol-mangling-version=hashed` added to `codegen`.
- Its corpus: one accepted configuration, one refusal (`legacy`).

No Rust source, test or manifest changes, so debug and overflow checks stay as they are.

Checked: the patch applies to the live tree; the three files equal those on g1-server and g1-m15; the 6 TypeScript admission tests pass (182 expectations before, 193 after) and the new accepted case fails without the schema line; the real admission reads the patched configuration; a small program built with `v0`, `legacy` and `hashed` runs its test harness and reports the panic location with each.

Price and risks:
- Every native unit key changes once, so everything is rebuilt, here and across the fleet. Disk is short.
- Commands run the sealed tool code. The schema line must be live there before the configuration line, or cargo is refused as an unowned flag.
- Backtrace frames of crates without debug info show a crate name and a digest instead of the path. `legacy` keeps paths, but its effect was not measured.

## What the flag changes (checked without a cargo build)

- The pinned `nightly-2026-07-20` accepts `-C symbol-mangling-version=hashed` only with `-Z unstable-options`; without it: ``error: `-C symbol-mangling-version=hashed` requires `-Z unstable-options` ``.
- `#[no_mangle]` names stay (`_semio_export` in a `hashed` cdylib). `type_name` is unchanged. Test names come from the source.
- Panic messages keep file, line and column.
- Backtraces: with line tables a frame keeps `at file:line`, but its function reads `crate::H1yRKPQqJ2hZ`. Without debug info (all third-party and framework path crates here) only that is left: the crate and a digest. Generic arguments are gone everywhere. Profilers (Instruments, samply) show the same names. Instances from the prebuilt `std` keep their `v0` names.
- Our readers of symbol names: the plugin function name map (`browser-bundle/.../function-names`) reads the wasm `name` section, which the patch does not touch. The unit cache digests the symbols an archive defines; digest names are a function of the `v0` name, so equal inputs give equal digests (not tested across machines). No Rust code of ours demangles a symbol.
- **Reach of `tests-memory.patch`: not limited to debug and test builds.** wasm entries are unchanged (a target entry replaces `[build]`), but `[build].rustflags` also applies to native **release** builds, whose crash reports would lose their function names. Cargo's configuration cannot limit it to a profile here: the launcher refuses `profile.*.rustflags` in the configuration ("Immutable Cargo profile or config-environment flag view unavailable").

## Without a rebuild on every machine

- A flag on the large test packages alone does nothing: a name is decided by the crate that instantiates it, so the whole closure must be compiled with the flag.
- A separate profile or lane for the large programs means a second copy of their closure. The raster test lanes are 10 to 11 GB each today; even at half that, it does not fit: 16 GB free, and every command stops below 13.5 GB.
- `tests-memory-raster-only.patch` (alternative): `[profile.dev] rustflags` in the raster workspace manifest. It reaches dev and test builds of that workspace only, not its release builds, not other workspaces. Cost: one rebuild of the raster closure on machines that build raster (hours here: dependencies build one at a time), and framework units stored twice (with and without the flag). It needs no admission schema change, **because the launcher reads compiler flags from Cargo's configuration and does not see manifest flags**. That is a gap, not a permission: declaring the flag in the schema is still right. Not checked: whether a wasm component is built from this workspace with a profile that inherits `dev`. My stopped build used such a manifest entry (in `/private/tmp/r6` only) for `-Z time-passes`, `-C save-temps`, `--print=link-args` and `-Z dump-mono-stats`.

## Rollout order, should the patch be wanted anyway

1. Admission schema and corpus (`🎟️admission`), saved alone. It admits one more value and changes no build.
2. Wait until the sealed tool that contains it is promoted on every machine. Commands run the sealed code.
3. At a quiet moment, `.cargo/config.toml`. Every native unit is rebuilt after this, everywhere; free disk first.
4. Rollback: revert the configuration only.

## Not verified

- Any real build with the flag: there is no "after" unit peak for any crate.
- The relink of the `raster-io-tests` closure.
- The split between `rustc` and linker for `raster-io-tests` and `raster-model` today (inferred).
- Run time of a full test run. Nothing here shortens it.

## Test counts

No Rust test is touched. `tests-1` ran 689 tests in 53 programs: `raster-io-tests` 38, `raster-editor-tests` 77, `raster-editor-wire-tests` 10, `raster-tests` 64.

## Builds done

One: `check-raster-crates.sh test tests-memory raster-io-tests` in `/private/tmp/r6` (with extra `rustc` flags for that package in r6's manifest only). It built dependencies for 47 minutes without reaching the test crate and I stopped it (`rc=130`). `/private/tmp/r6` also holds the patched files and a `node_modules` link.

## Repeating a relink

`tests-memory-link/`: `pick.py` (root symbols of an existing test program), `closure.py` (rlibs of one test unit, from a lane's fingerprints), `link.py orig|short`, `ld.sh`, all with `TM=<empty folder>`; start `ld.sh` through `repo capacity run`. Lanes are collected at any time, so clone the rlibs into the work folder (`clonefile`) before linking.

## Getting the three crates tested once

Sizes (telemetry peak, then the reservation in `tests-three-quiet.sh`): `raster-editor-tests` 4.0 GiB / 4608 MB, `raster-editor-wire-tests` 5.7 GiB / 6144 MB, `raster-io-tests` 5.8 GiB / 6400 MB.

### On the fleet (not started)

```
repo fleet run --on g1-server --memory=7168 test-file -- "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🥣️companion/🦀️.rs"
```

and the same with `✏️editor/🧪️tests/🥣️companion/🦀️.rs` and `✏️editor/🧪️tests/🥣️wire/🦀️.rs`. Syntax read from the command's parser; fleet runs have no dry run. `repo test-file <file> --dry-run` shows the route: `repo cargo ... test --manifest-path <leaf> -p <crate> --lib`.

- **Transfer:** a request of at most 512 KiB (test path, content digest, replica cut, `SEMIO_TEST_*` values) and a result of at most 8 MiB. No sources and no build outputs: the worker builds from **its own replica of the live tree**, not from `/private/tmp/r2`.
- **Why not per compiler unit:** the unit offload takes linked units only for `cdylib`, `dylib` and `staticlib`, so a test program's link never leaves the machine.
- **Workers** (`repo fleet status --section=hosts`, one sample): `g1-server` has 32 GB, 16 GB available, 36 GB free disk, but load 45. The 16 GB machines had 7 to 9 GB available, which after the 3.3 GB floor carries `raster-editor-tests` at most. Linux `g1-m04` has 99 GB free disk and 7 GB available.
- **Unknown:** whether a worker accepts it (`repo fleet why-not-ready` answered "The fleet store could not be read"), and whether a cold closure finishes within the run's time limit.

### In a quiet window here

`tests-three-quiet.sh [editor] [wire] [io]`, on `/private/tmp/r2`. Per crate: first with the 1536 MB grant, which builds the dependencies, then with the large one for the link. It starts nothing while a `tests-<n>` run or the playground exists, withdraws its own queued run when one appears, and needs 15 GiB free disk. Syntax checked, never run.

What fits: a reservation needs that much above the 3276 MB floor. Today the best sample was 9262 MB available (about 6.0 GB above the floor); often it was 1.1 to 2.7 GB, with no build of ours running, because the fleet sidecar tree (4.7 to 5.1 GB) and Claude (2.0 to 2.3 GB) hold the rest. So `editor` fits in a good window, `wire` barely, `io` probably not. A truly quiet machine was not observed.

## Splitting stdio (design, nothing changed)

### The edges

`raster-io` itself brings only `stdio-semio-image` (47 stdio crates); the format bridges are already in `raster-io-formats`. The rest comes through **one edge**: `raster-editor -> stdio-semio`, the aggregate, used only for `type Members = semio_s_artifact_stdio_semio::SemioMembers` (`✏️editor/🖥️app/🦀️.rs:162`) and one assertion on it. It takes the closure from 47 to 193 stdio crates. `raster-io-tests` gets it only through its dev-dependency on the top raster crate, needed for `declaration()` in two SQLite laws; `declaration()` names the editor.

| Test crate | Crates today / after | rlib bytes today / after | Relink of every 4th rlib, peak resident |
|---|---|---|---|
| `raster-io-tests` | 808 / 585 | 4.76 / 3.03 GiB (-36 %) | 1.56 / 1.08 GiB (-31 %) |
| `raster-editor-tests` (and `wire`) | 802 / 638 | 4.75 / 3.54 GiB (-25 %) | 1.56 / 1.18 GiB (-24 %) |

The sample keeps every 4th rlib of the kept and of the removed set, original names, `empty main`. Resident is 1.23 times the input bytes, which for the whole `raster-io-tests` closure gives 5.9 GiB against the measured 5.82, so the estimate after the split is **about 3.7 GiB for `raster-io-tests` and 4.4 GiB for the editor crates** (`wire` 5.66 today). No crate gets near 1.5 GB: the remaining 3 GiB are framework, kernel and plugin, which every test that opens the app needs.

One counter-example: the 2026-12-15 audit narrowed the members to the image member, cut 1.9 GB of link input and saw the same peak (6632 MB) in the authoring law. The layout was different then. So a real build has to confirm this.

### Step 1: `raster-io-tests` (tests only, no product change; after the `tiles-switch-*` patches)

- `🚪️io/🧪️tests/🥣️companion/🦀️.rs`: remove the `io_sqlite_snapshot_tests` mount.
- `🗿️artifacts/🖨️raster/🦀️.rs` (top crate): add that mount under `#[cfg(test)]`, pointing to `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs`. The file itself is not edited, so the tile patches that edit it do not conflict.
- `📦️packages/🦀️rust/Cargo.toml` (top crate): dev-dependencies the file needs and the crate lacks: `semio-framework-artifact-reference`, `semio-framework-pack`, and whatever the mounted `🛬️original-snapshot-owners` harness uses (not checked).
- `🚪️io/🧪️tests/🥣️companion/📦️packages/🦀️rust/Cargo.toml`: remove `semio-s-artifact-raster-raster`.
- The nine tests of that file then run in the top crate, whose test program links the editor anyway. Not checked: whether another law in `raster-io-tests` relied on registrations those two made.

### Step 2: the editor (a product change, needs a decision)

A raster document composes image children only, so the editor can name a member set of its own:

- new `✏️editor/👥️members/🦀️.rs`: `semio_os_kernel::space_member_groups! { pub enum RasterMembers, RasterMembersOpen { Image(semio_s_artifact_stdio_semio_image_member::SemioImageMember) } }`;
- `✏️editor/🦀️.rs` (or the crate root that mounts it) and `✏️editor/📦️packages/🦀️rust/Cargo.toml`: mount it, replace `semio-s-artifact-stdio-semio` by `semio-s-artifact-stdio-semio-image-member`;
- raster `Cargo.toml`: workspace dependency for the image member, `Cargo.lock` update, `📋️build-owners.json` if the new folder needs an owner;
- `✏️editor/🖥️app/🦀️.rs`: `type Members = RasterMembers`;
- `✏️editor/🌱️initialization/🎟️registration/🧪️tests/🦀️.rs`: the `TypeId` assertion.

The decision: the app can then no longer open a child of any other semio subset. I found no code that creates one, and did not check the hosts.

## Decisions (coordinator, 2026-12-23, later)

- Step 2 (image-only members) is **rejected**: raster must be able to open children of the other semio types.
- Step 1 is written as `tests-memory-step1.patch`, not applied.
- No fleet run now. `raster-build` runs `tests-three-quiet.sh` for `raster-editor-tests` after `tests-3c`.

## `tests-memory-step1.patch`

Apply **after** `tiles-switch-stage1`, `-stage2` and `-testsplit` (it is cut against live plus their hunks for these files; it does not apply to live without them). Six files: the top crate's `🦀️.rs` (mount) and `Cargo.toml` (five dev-dependencies), the SQLite test file (four fixture paths, now relative to the top crate; `crate::declaration` in two places), the io-tests `🦀️.rs` and `Cargo.toml` (top crate removed), and `Cargo.lock` (both entries, edited by hand). No new crate, so no `📋️build-owners.json` or package list entry.

Checked: applies to that base; the three manifests and the lock parse; the three Rust files parse with `rustfmt`. **Not compiled, no test run.** The dev-dependency list comes from reading the test file and the harness it mounts. The nine tests (ten with the tile root test) move from `raster-io-tests` to the root crate, so `raster-io-tests` has that many fewer; `test-snapshot-sqlite native`, which runs only the root crate, reaches them again.

## Keeping every child type without `stdio-semio` in the editor (design, nothing changed)

### How others do it

31 editors write `type Members = SemioMembers`. Puzzle 5d, process 3d, DIN 18599, layout and GIS name a member enum of their own crate, each a narrow set. Only framework test adapters pass `C::Members` through. **No plugin hands the set in from outside.**

### What would not work

- **The `stdio-semio-members` crate** (`🧿️semio/👥️members`) already defines the same 18-member enum, is registered, and nothing uses it; the aggregate declares a second copy. Making the editor use it keeps every type and needs no generics, but removes only 24 of 802 crates and 0.14 of 4.81 GiB (-3 %). The weight is in the 18 member crates, so **any build that can open every type links them**. Worth doing as a cleanup of the duplicate, not for memory.
- **A runtime registry of member factories:** `MemberFactory` is a type with constants and an associated open operation, and the store is generic over it. That is a framework redesign.
- **A wrapper in the top crate:** `ArtifactEditor` and `RasterPlayApp` are both foreign there, so the implementation cannot move without moving everything that names `EditorApp<RasterPlayApp>`.

### The type parameter

`pub struct RasterPlayApp<M>(PhantomData<fn() -> M>)`, `impl<M: ReferenceSpaceMember + MemberFactory + Send + 'static> ArtifactEditor for RasterPlayApp<M> { type Members = M; }`. The root crate and the hub composition pass `SemioMembers`; editor test crates pass an image-only test set. The app opens the same types as today.

| Files | Change |
|---|---|
| `✏️editor/🖥️app/🦀️.rs`, `🌱️ephemeral/🦀️.rs` | the struct, its impl, the helpers; the `static PROVIDER` (line 462) cannot use `M` inside a function and becomes a constant of a generic impl |
| `✏️editor/🧵️retained-commands/🦀️.rs` | 20 references; factories and jobs become generic types |
| `✏️editor/📤️export`, `🎞️reserved-import` (two files), `🌱️initialization` (two files), `🎮️commands`, `🔌️app-assembly` | add `M` to the impls and functions |
| editor `Cargo.toml` | drop `stdio-semio` |
| root `🦀️.rs`, `Cargo.toml`; `🌎️hub/🧩️compositions/🖨️raster` (`🦀️.rs`, app, surface test) | pass `SemioMembers` |
| about 14 test files in the editor, plus their manifests | about 42 references |

Size: about 115 references in about 28 files, then check rounds over the raster workspace and the hub composition.

Gain, for editor test crates only: the image-only relink above, -25 % (`wire` 5.66 to about 4.3 GiB, estimate).

Price: the editor stops being compiled once. A generic editor is compiled into every crate that names a member set: the seven editor test crates, the root crate and the hub composition. `rustc` memory and time of each of them go up, and sibling test crates cannot share those instances. The editor's code is large (the session rlib alone is 228 MB), so the loss may eat the gain. **Recommendation: do not do it without first making one test crate generic and measuring both `rustc` and the link.**
