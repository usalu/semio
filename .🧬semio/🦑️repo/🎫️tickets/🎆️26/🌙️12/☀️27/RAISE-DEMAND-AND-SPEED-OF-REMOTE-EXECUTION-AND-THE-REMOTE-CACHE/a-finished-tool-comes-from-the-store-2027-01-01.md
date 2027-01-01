# A finished tool comes from the store, 1 January 2027

Stage `a-finished-tool-comes-from-the-store-stage`, over the three stages of today's round. **No TypeScript test, type check, compile or real job has run yet.** The Python models agree with their JSON cases, and all nine TypeScript files parse.

## What it does

1. The worker computes one key from the received source and its own compiler, in a thread of its own.
2. Under the key lies one ordinary action result that names the program.
3. On a hit the worker fetches the program, checks size and sha256, makes it executable and names it in the plan. The runner then has no `tool-build` step.
4. On a miss, or any fault on the way, the tool is built as today. One line in English and German says why.
5. After a green tool build the worker stores the program, but only if every file Cargo's dep-info names is in the set of the key. Otherwise nothing is stored and the log names the first such file.

A job without `--artifact-tool` computes no key and asks the store for no program.

## What the key holds

| Part | From |
|---|---|
| Local crates of the tool | `manifestClosureV1`, which already follows both workspaces |
| Files their sources reach | `reachedFilesV1`, the scan the unit key uses |
| Files of the source | every sent file below each manifest's folder and below the folder of each reached source, the reached data files, all manifests and Cargo configurations in or above those folders, and the lock |
| Compiler | `rustc -vV`, standard library by content, the linkers Rust brings, host, macOS SDK and major version, contract version of the unit cache |
| Compiler policy | see below |
| Environment | the names the unit key selects, compiler flags and `CARGO_PROFILE_*`, `CARGO_BUILD_*`, `CARGO_TARGET_*`, and every name the sources ask for with `env!`, set or not |
| Rest | tool row, format version, path of the source on the Mac |

If any part cannot be read there is no key. Sums come from the record the receive step writes from the carried manifest. The manifests are parsed a second time, because the closure does not hand out the source paths in them.

The path is in the key because a program can contain `CARGO_MANIFEST_DIR`. Macs whose checkout lies under another path therefore do not share a program.

### The compiler policy, traced

- `repo cargo` renders the profile from tables **compiled into the installed `repo`**, not from the checkout. So the key holds the installed generation of `repo`.
- Cargo runs with the checkout as its working folder. It reads `.cargo/config.toml` there and in every folder above, and in the Cargo home of the Rust cache. Their sums are in the key.
- To be strict, the sums of four policy folders of the checkout are in it too: compiler ingress, build profile, Cargo mode and the unit cache schema.

## What would still go unseen

- A file that a macro or a build script reads without telling Cargo, outside all those folders. The tool's local crates have no build script today. Of the four macros two read files; `os-kernel-dsl-derive` tracks what it reads, and `value-derive` puts an `include_str!` of the file into the code. Their tables lie in held folders.
- An environment name a macro reads without `env!`.
- The version of the system's C compiler and linker beyond the SDK. The unit key has the same gap.
- A change of the unit cache's own code that should have raised its contract version and did not.
- A difference between the compiler the worker finds and the one `repo cargo` starts. Both follow the same toolchain file, but nothing compares them.

## How often it will miss

On the live tree the set has about 13,100 files, 7,000 of them tests. A change in any of them means a build as today. The commits cannot tell how often that is, because each collects about a day of work. If it misses too often, leaving out tests is the first lever.

The first real job decides whether anything is stored at all: no dep-info of this tool was on the hub, so its real list has not been compared with the set. If a file lies outside, the log names it.

## Trust

As for units: only a signed `cache-write` request of a fleet Mac can write, the first result of a key stays, and the reader computes the key itself. The entry carries no signature that a reader checks, exactly as for units.

## Why the first design was not built

### 1. The input set misses most crate manifests (wrong hits)

Point 2 takes the sources from Cargo's dep-info and adds "every Cargo.toml above those files". In this repo a crate's manifest usually lies beside its source, in `📦️packages/🦀️rust/`, and not above it. Example: `🔤️json/🦀️.rs` belongs to `🔤️json/📦️packages/🦀️rust/Cargo.toml`.

Measured by following the normal and build dependencies of `semio-plugin-describe` through both workspaces (`/` and `🧰️framework`), optional ones included:

| What | Count |
|---|---|
| Local crates | 398 |
| Library source not below the crate's own Cargo.toml | 301 |
| Of these, with a features table or feature settings on a dependency | 121 |
| Further crates whose root file is in the package folder but names modules outside it with `#[path]` | 94 |
| Build scripts | 0 |
| Procedural macros | 4 |

A changed feature in one of those manifests can change the program without changing `Cargo.lock`. The record would still match, and the old program would run. "All files of the crate folder" has the same problem, because the folder of the manifest does not hold the sources.

### 2. The store refuses the second Mac's record

Point 1 keeps a list of candidates under one key, so the entry has to be rewritten. The server (`🌐️remote-cache/🖥️server/🟦️.ts`, `🧾️provenance/🟦️.ts`) refuses that:

- An `ac` entry must be a Bazel `ActionResult`, not free JSON.
- If another Mac already stored a different result under the key, the write gets 409 and counts as a divergence. This is the rule for units too.
- There are two exceptions: a few named classes where the newest wins, and the header `x-semio-expect`, which replaces an entry only if it is still the one that was read. `writeActionResult` in `🗄️content/🟦️.ts` cannot send that header.

With that header two writers would be safe, so this alone could be repaired.

### 3. The protection would be weaker than for units

What units rest on today:

- Writing needs a request signed with the `cache-write` key of a fleet Mac. The signature binds the hash of the body. A Mac of another group may not write.
- The server notes which Mac wrote an entry. The entry itself carries no signature that a reader checks.
- Blobs are addressed by their sha256.
- The reader works out the unit key from its own files. The first writer's result stays.

The record differs in two ways:

- **The writer says what the program depends on.** A record with a short or empty set, by fault or intent, would match almost every later source with the same lock. A wrong unit can only hit its one exact key.
- **The record must be replaceable by other Macs.** A unit is not, outside the header above.

### 4. Smaller gaps

- The lookup key lacks the macOS SDK and the selected environment. The unit key holds both for a linked program.
- Which files of the worker's checkout decide the compiler policy was not traced to the end.
