# Native inputs of the `repo-mcp` readiness stage (round 11)

Built outside the live tree, in a clone at `/private/tmp/claude-501/s/894398857286/scratchpad/native-inputs/v` (unchanged twin: `.../native-inputs/v0`). Deliverables are in `/private/tmp/claude-501/s/894398857286/scratchpad/native-inputs/new/`, and the landing manifest is `/private/tmp/claude-501/s/894398857286/scratchpad/native-inputs/manifest.json`. Base: live `🚦️ready/🟦️.ts` at sha `bd3cf9a6987b`. The live file moved from `045885af6287` during the work, by one unrelated line in `createRealReadyBlockerReporterV1`; the delivered file is rebased onto it.

Module: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🦀️native-source/` (below: `🦀️native-source/`).

## 1. The rule

The inputs of `repo-mcp` are derived. Nobody writes them by hand.

- **Rust sources of the tree** (`readyNativeSourcePathsV1(root)`): every `*.rs`, `Cargo.toml`, `Cargo.lock` and `build.rs` file below `🧰️framework/🔨️modules` and `🧰️framework/🛍️products/🦑️repo`, plus the workspace files `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` and `.cargo/config.toml`. Build output and caches are skipped (`node_modules`, `target`, `.cache`, `.git`, `🗑️generated`). Only regular files count, so links are not followed.
- **Plus every path in the input record of the installed release** (`.🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo/native-inputs.json`, schema `Record`). The release writes it from the dep-info of the units it compiled. Dep-info lists every `include_str!`/`include_bytes!` target, wherever it lives.
- The old rule is removed with no fallback and no compatibility layer. That rule took every `*.json` in folders named `🧬️schema`/`📖️texts`, plus every `🔣️.json`, plus a regex scan for `include_str!`.
- **Inputs unknown.** If the record is missing or invalid, the state is `unknown` (`absent` or `invalid`). Two coordinator reviews tightened this rule: the unknown set may be wider than what the build reads, never narrower.
  - The inputs are then the Rust sources plus everything a scan derives (`readyNativeEmbeddedV1`). The scan never uses a hand-written list.
  - **Tokens, not regex.** The scan reads Rust tokens (`readyRustTokensV1`). Text in strings, raw strings, comments and `quote!`/`quote_spanned!` template bodies is no embedding site.
  - **Literal embeds.** `include_str!`/`include_bytes!` with a string literal resolve against the `.rs` folder, and count whether they exist or not. A target outside the tree, an absolute path or a target in a skipped directory is dropped.
  - **`concat!(env!("CARGO_MANIFEST_DIR"), "…")`** resolves against every package whose manifest folder or declared target folder (`[lib]`/`[[bin]]`/`[[test]]`/… `path`) lies above the source. A result that exists counts, and a folder counts with all its files. If no package resolves it, the place is named.
  - **`concat!(env!("OUT_DIR"), …)`** reads a file a build script wrote. Every build script below the roots counts (next point), so this embed counts as followed.
  - **Build scripts.** A package's build script is `build = "…"` in `[package]`, else `build.rs` beside the manifest. `build = false` means none. The script is its file plus every `mod` it declares (`readyRustModulesV1`), through `#[path = "…"]` or Rust's default module paths.
    - Literal `cargo:rerun-if-changed=` / `cargo::rerun-if-changed=` paths resolve against the package folder. A folder counts with all its files.
    - With no declaration at all, the whole package folder counts, as Cargo reruns the script on any change in its package. Build output and cache folders are excluded.
    - A computed declaration (`format!`, `{}`, a loop over a computed list) is named. The whole package folder counts, and so does every file that a string literal of the script names against the package folder or the tree root.
  - Everything the scan cannot follow is named as `<source>:<line>` in the state and in the line, never skipped silently.
  - The stage digest carries the state, so the stage is due once and the install writes the record.
  - The readiness says it in both languages on every change of state:
    `the stage repo-mcp: native inputs unknown, building once to learn them (…); until then the Rust sources, their literal include_str!/include_bytes! targets and what the build scripts declare count, N files; K embeddings or build-script inputs cannot be followed from literal paths (…), the first at <source>:<line>`, plus the German text.
  - With a valid record, the record plus the Rust sources decide and no scan runs.
- **Measured on the clone of the live tree today:**
  - The old rule listed 16,879 files. 9,085 of them were not Rust, manifests or locks.
  - The new rule has no record yet, so the state is `unknown/absent`. It lists **10,783 inputs**: 7,792 Rust files and 2,991 derived files. Building that list took about 17 to 22 s on the loaded machine.
  - Once the record exists, the inputs shrink to the 7,792 Rust files plus what the record names. The measurement in `repo-mcp-refresh-measure-round11.md` puts that at about 470 to 1,200 data files.
- **Build scripts below the roots:** 7.
  - `⌨️cli`, `📖️help/🗃️data` and `📝️worker-report` declare nothing, so their whole package folder counts. `⌨️cli` also includes the `🗂️queries/🏭️catalogues` module.
  - `🔌️mcp` declares a literal path, which is followed.
  - Host-capacity (`build = "../../🏗️compile/build.rs"`), `🚀️launcher/📦️workspaces` (through the `🏭️metadata` module), `⌨️cli` (through `🏭️catalogues`) and `🔄️native` compute declarations.
  - Checked on the clone, the scan covers:
    - the host-capacity schema `🔣️.json`;
    - the `⚙️operations/🔣️catalog.json` catalogue and the other catalogues `🏭️catalogues` reads by literal;
    - the launcher policy `🧬️schema/🔣️.json`;
    - the `🔌️mcp` `🏗️build-surface.json`.
- **Still named (4 places on the live tree).**
  - `🌡️host-capacity/🧬️schema/🏗️compile/build.rs:26`: the path is a literal, joined at run time. It is covered by the literal rule.
  - `🗂️queries/🏭️catalogues/🦀️.rs:30`: `read(path)`. The literal catalogue paths are covered.
  - `🚀️launcher/📦️workspaces/🏭️metadata/🦀️.rs:44`: the policy file is covered. The further files it names come from that policy's own JSON fields (`sourceSchema`, `consumerSchema`, `managerDirectory`/…, `budgetPolicy`, `nativeSchema`). The scan cannot read those, so they stay unfollowed until the record exists.
  - `🔄️native/📦️packages/🦀️rust/build.rs:23`: `native_watched` watches `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.cargo/config.toml` and all of `🧰️framework`, and only in release builds without `SEMIO_NATIVE_SOURCE_DIGEST`. The install gives that digest, so this path is not taken there.
- **The 4 earlier "macro or string" places are checked and dropped:**
  - The `📤️generation` test (`include_str!($path)` inside a string checked by `contains`), the `🗣️dsl` carrier test (`"include_str!("` as a string searched in other files) and the `🏭️generated-sources` test (escaped Rust code inside a string) are text, not embeddings. The tokens now treat them as strings.
  - The `📸️snapshot` derive is the `quote!` template of the proc macro `owned_json_file!`. No file below the roots calls that macro, so nothing is embedded today. `quote!` bodies are no embedding site.
  - A future caller would read its file through the macro's tracked path. That reaches the dep-info record, not the unknown-state scan (see risks).
- **Earlier counts, superseded:** 10,772 inputs and 25 named places after the first fix, 7,792 before it.

Texts and constants live in `🦀️native-source/🧬️schema/🔣️.json` (`Policy`, EN and DE).

## 2. The artefact the install must write (other session)

**File.** `native-inputs.json` beside the release binary, in the folder `dirname(canonicalMcpBinV1(root,"release"))`. The schema is `🦀️native-source/🧬️schema/🔣️.json#/definitions/Record`:

```json
{"version":1,"source":"<cut digest>","inputs":["<root-relative / path>", "..."],"digest":"<readyNativeInputDigestV1 over inputs, read from the build tree>"}
```

`inputs` are unique, `/`-separated and ordered by UTF-8 bytes. They hold the Rust sources of the build tree plus every dep-info path inside the build root.

**The one call that writes it.** The release producer is `💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts`, function `produceFrozenRepoReleaseV1`, inside the `consume` of the compiler capture. There, `view.observation` is already decoded for `repoReleaseInputsV1`:

```ts
import {READY_NATIVE_INPUT_POLICY_V1,readyNativeInputRecordV1} from "<…>/🛰️sidecar/🚦️ready/🦀️native-source/🟦️.ts";
import {cargoDepInfoResolvedSourcesV1} from "<…>/🏗️native-build/🧾️receipt/🟦️.ts";
const provenance=decodeCargoProvenanceV1(view.observation);
const record=readyNativeInputRecordV1({root:cut.root,source:cut.digest,sources:provenance.units.flatMap(unit=>unit.depInfo.flatMap(cargoDepInfoResolvedSourcesV1))});
await writeFile(join(retained,READY_NATIVE_INPUT_POLICY_V1.record.file),`${JSON.stringify(record)}\n`);
```

- **Native fallback (`compileNative`).** Use the same call. Take `sources` from the uplifted dep-info of both executables (`<fallback target dir>/release/repo.d` and `repo-dispatch.d`), parsed with `cargoDepInfoSourcesV1(text)`.
- **`root` must be the root the compiler saw.** That is the frozen cut root (`plan.facts.root`). Dep-info paths outside it are dropped: toolchain, registry and build-dir `OUT_DIR` files. Those are covered by `Cargo.lock`, the toolchain identity and the `.rs`/`build.rs` that generate them.
- **Carry the file with the release.**
  - `stageFrozenRepoReleaseV1` copies it beside the binary and lists it in `.semio-artifact.json`.
  - `shareReleaseArtifactsV1({artifacts:[name,receiptName,dispatcherName,READY_NATIVE_INPUT_POLICY_V1.record.file]})`, so a release fetched from the fleet carries it.
  - The fleet publication (`🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🦀️.rs`, `publish`) writes the record beside `record.json`. This is Rust and needs a native rebuild.
- **Adopting a promoted generation:**
  ```ts
  readyNativeInputDigestV1(workerRoot, record.inputs) === record.digest
  ```
  `record` is the input record the promoted generation carries.

## 3. Interface

Module: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🦀️native-source/🟦️.ts`

```ts
export type ReadyNativeTreeV1=Readonly<{hash(path:string):string|undefined}>;
export function readyNativeInputDigestV1(tree:string|ReadyNativeTreeV1,inputs:readonly string[]):string;
```

- **`tree`** is either a root directory or a reader. A reader returns the lowercase SHA-256 of the regular file at a root-relative `/` path, or `undefined` if there is none.
- **Digest** = `sha256("semio.ready.native-inputs.v1\n" + Σ path "\0" (sha256(bytes) | "absent") "\n")` over the normalised inputs.
  - Inputs are normalised: `\` becomes `/`, empty and `.` segments are dropped, repeats are removed.
  - They are then ordered by UTF-8 bytes. The order of the input list and the separator do not change the result.
  - A missing file (`absent`) differs from an empty one.
  - An absolute path, a drive path or a `..` path throws.
- **Other exports:**
  - `readyNativeInputRecordV1({root,source,sources})`: the producer above.
  - `readyNativeDepInfoPathsV1(root,sources)`: pure. Handles both POSIX and Windows spellings.
  - `readyNativeInputsV1(root)` and `readyNativeInputsFromV1(files,recordText,read)`: the state and the inputs, plus `unfollowed` when unknown.
  - `readyNativeEmbeddedV1({files,read})`: pure. Returns the derived targets and the unfollowed places.
  - `readyRustTokensV1(text)`, `readyRustModulesV1(tree,root)` and `readyNativePackagesV1(tree)`: pure. They give the tokens, the module closure and the Cargo packages with their build scripts.
  - `readyNativeTreeFilesV1(root)`: every file below the roots.
  - `readyNativeSourcePathsV1(root)`.
  - `readyNativeInputTextV1(inputs,stage)`.
  - `READY_NATIVE_INPUT_POLICY_V1`, `READY_NATIVE_INPUT_RECORD_V1`.
  - `readyNativeTreeV1(root)`, `readyNativeInputPathV1`, `readyNativeInputOrderV1`.

**Stage digest** (`🚦️ready/🟦️.ts`):
- `measure` attaches `native:ReadyNativeInputsV1` to the `repo-mcp` stage. It re-reads the inputs every `listingMilliseconds` (30 s) and says the state when it changes.
- `readyDigestsV1` appends `native\0<state>\0<readyNativeInputDigestV1({hash:path=>hash(path,stage)}, paths)>\n` to the stage digest text. It reuses the stat-stamped hash cache of the stage.
- Stages without `native` hash exactly as before, so every pure `readyDigestsV1` test is unchanged.

## 4. Tests

**Vectors and oracle.**
- `🦀️native-source/🧪️vectors.json` holds 40 trees, 27 comparisons, 9 explicit digests, 4 digest comparisons and 2 dep-info mappings.
- `🦀️native-source/🐍️.py` is the independent model. It uses `hashlib`, `ntpath` and `posixpath`, and reaches every expectation.
- `🦀️native-source/🧪️tests/🟦️.test.ts` builds each tree on disk, reads it through the TypeScript module, and checks both the vectors and the oracle.

The required cases:
- A JSON file in a `🧬️schema` folder that no crate reads: `base` = `unread-schema-changed`, same digest.
- A JSON file a crate includes: `read-schema-changed` differs. So does a data file outside the roots (`embedded-elsewhere-changed`).
- A `.rs` change: `rust-changed` differs.
- A new `include_str!` target:
  - `new-include-before-rebuild` differs, because the `.rs` change is an input.
  - `new-include-after-rebuild` lists the target.
  - `new-include-target-changed` differs.
- Separators: `posix` = `windows` = `mixed-reordered`. Missing and empty differ.
- Inputs unknown:
  - `unknown-absent` and `unknown-invalid-*` cover JSON errors, `..`, a backslash, UTF-16 order, a missing source and a missing digest.
  - The unknown state never widens: `unknown-absent` = `unknown-absent-read-schema-changed`.
- Byte order versus JS default sort: `known-utf8-order` and `unknown-invalid-utf16-order`. A mutation check that swapped in the JS default comparison failed exactly `unknown-invalid-utf16-order`.

- Coordinator fix, without a record:
  - an embedded JSON change changes the digest (`unknown-absent-read-schema-changed`, `unknown-absent-embedded-elsewhere-changed`);
  - an unembedded one does not (`unknown-absent-unread-schema-changed`).
- Coordinator fix, with a record, the record decides: `record-without-read` = `record-without-read-read-changed`. The `.rs` embeds that file, but the record does not name it.
- Second coordinator fix (build scripts), all in the `build` tree:
  - a declared data file and a file below a declared folder change the digest; an undeclared file of the crate does not;
  - a computed declaration: the file its literal names changes the digest (`build-computed-literal-changed`), and so does any file of its package (`build-computed-package-changed`);
  - a script that declares nothing: any file of its package changes the digest, a file beside the package does not;
  - a module of a build script declared through `#[path]` with a computed `read(path)`: its relative and its root-relative literal files change the digest (`build-module-literal-changed`, `build-module-rooted-changed`), and the computed site is named;
  - a test embed through `CARGO_MANIFEST_DIR`, owned through a `[[test]] path`, changes the digest;
  - with a record, a declared file the record omits changes nothing (`build-with-record*`).
- Coordinator fix, non-literal embeddings are reported (`unknown-non-literal`):
  - an `OUT_DIR` embed is followed. A `macro_rules!` argument (line 2) and a `CARGO_MANIFEST_DIR` path that no package resolves (line 7) are named;
  - text in a string, a raw string, line and block comments and a `quote!` template is no embedding;
  - escaping and absolute literals are dropped, a missing target counts, and a `my_include_str!` lookalike is ignored;
  - with a valid record nothing is reported (`known-non-literal`).
- Mutation checks for the build-script rules. Each failed the named vector:
  - no package folder for a silent script: `build`;
  - no module closure: `build`;
  - no template skip: `unknown-non-literal`;
  - `OUT_DIR` named instead of covered: `unknown-non-literal`.
- Earlier mutation checks:
  - dropping the literal targets fails `unknown-absent` and the readiness unknown test;
  - dropping the non-literal report fails `unknown-non-literal` and the text test.

**Readiness tests** (`🚦️ready/🧪️tests/🦀️native-source/🟦️.ts`, rewritten):
- On real ports, an unread schema change moves no stage.
- An `.rs` change, a `Cargo.lock` change or a change to an embedded JSON file moves only `repo-mcp`.
- A missing record gives the EN/DE unknown line. The digest then moves with an embedded JSON file and not with an unembedded one.
- A valid record makes the inputs known. An invalid one says so in both languages.

**Results** (`nice -n 10`, at most 3 runs at once):

| run | result |
|---|---|
| strict node parse of the 4 changed `.ts` files | `strict parse ok` |
| `tsc` on `🦀️native-source/🟦️.ts` and its test | 0 errors (after the build-script fix) |
| `tsc` on `🚦️ready/🟦️.ts` and the readiness test (7 GB heap) | 0 errors in the changed files. 239 errors in other files, reached through the import graph, that this change does not touch. I did not compare that count with `v0`. |
| `🦀️native-source/🧪️tests/🟦️.test.ts` | 7 pass (after the build-script fix; includes a token test) |
| `🧪️tests/🦀️native-source/🟦️.ts` | 4 pass (after the build-script fix) |
| 28 existing readiness test files that use the ports or digests (after the build-script fix) | 24 files all pass, 4 files with 1 failure each |

The 4 failing files, rerun in the unchanged clone `v0`, fail there identically:
- `⏳️tools-grace/🧪️tests/🔄️handoff/🟦️.ts`: `private-repository-parent-too-deep`. The clone path is too deep.
- `🧪️tests/🔄️refresh/🟦️.ts`: 18 pass, 1 fail, "the refreshing patch rewrites only working states …".
- `🧪️tests/🧾️stage-completion/🟦️.ts`: 9 pass, 1 fail, "fixture never waits".
- `🧪️tests/🟦️.ts`: the readiness main suite calls `repo` and fails in any clone (`process.routing.workspace-root-with-paired-build-and-package`).

## 5. Frozen files: what someone else must change

- **`🚦️ready/🧬️schema/🔣️.json` is Rust-included** (📐️observation, 🩺️workers, why-not-ready, fleet-status readers). I did not change it.
  - Its `definitions.NativeSourceInputs`, which encodes the old rule, is dead after this landing. Remove it with the next native rebuild.
  - Its `Status` schema has no field for the input state. The state is visible through the readiness line and the stage digest, not in `ready.json`. A `nativeInputs: "known"|"unknown"` field there needs the same rebuild.
- None of the 7 delivered files is included by Rust. The manifest marks this with `rustIncluded:false` per file.

## 6. Risks

- **Unknown state, what the scan still cannot see.** The record closes each of these, because dep-info lists what was actually read.
  - Files named only inside data, such as the launcher policy's JSON fields, are not followed.
  - A proc macro that reads a package file (`owned_json_file!`) is not seen at its call sites. There are none today.
  - A `CARGO_MANIFEST_DIR` embed in a module reached only through `#[path]` from a package whose folders do not lie above it: it is named if no candidate resolves, but a wrong candidate that happens to exist would be taken silently.
  - Build scripts of packages outside the roots are not scanned. The only one (`💻️os` wgpu renderer) is not part of the `repo` binary.
- **Unknown-state scan cost.** While the state is unknown, the scan:
  - lists every file below the roots;
  - tokenizes every `.rs` that mentions `include_` and every build-script module;
  - repeats on each 30 s listing.
  This takes about 17 to 22 s on the loaded machine. A valid record stops the scan.
- **The release record should also hold the build scripts' rerun paths.** Partition capture keeps rustc's unit dep-info, and that may not list the `rerun-if-changed` paths of build-script runs. The producer should add them from the build-script output to the `sources` of `readyNativeInputRecordV1`; Cargo's uplifted `.d` already holds them for the native fallback.

- **Learning run.**
  - The record appears only after the install ran, and the state is part of the digest. So the first run on a tree without a record is followed by one more run. That second run is a cache hit of the same cut.
  - The same happens once when the set of embedded files changes, because the record lists the new target only after the rebuild.
  - A run is never skipped. The new rule only adds this one follow-up run.
- **Record only as good as dep-info.**
  - The release build compiles `repo` and `repo-dispatch` in release mode. Files that only tests or other platforms embed are not inputs. That is correct for the binary.
  - A `#[cfg(windows)]` `include_str!` is in the dep-info only of a Windows build. A macOS-built record therefore lacks it. A worker compares only with a release of its own target, so the record fits its own platform.
- **Generated sources** under the build dir are dropped. Their generators (`build.rs`, `.rs`) and inputs are covered. Data files a `build.rs` reads through `rerun-if-changed` appear in the uplifted `.d` of cargo, not in rustc's unit dep-info. The partition capture must keep the build-script dep-info units for those.
- **Record location duplicates `canonicalMcpBinV1`.**
  - The folder segments in `Policy.record.directory` repeat the path of `📚️library/🚨️policy/🖥️cli/🟦️.ts`. I did not import that module into the readiness closure.
  - If that path moves, both must move. A better home for the segments is a schema of the CLI policy, which both would read.
- **Unicode.** Paths are hashed as spelled. NFC and NFD spellings of one name differ. APFS preserves the spelling the replica writes, so trees agree as long as the replica keeps names byte-exact.
- **Walk cost** is unchanged: the same roots are walked every 30 s, about 16 to 20 s on the loaded machine. The hash set is about half as large.
- **Coordination.** I did not touch `📥️source/🔏️closure/*`, `🏛️sealed/*` or `🪂️sealed-fallback/`. The live `🟦️.ts` must still be `bd3cf9a6987b` at landing. Otherwise apply the 3 small hunks by hand: the import, `readyDigestsV1`, `measure`.

## 7. Manifest

`/private/tmp/claude-501/s/894398857286/scratchpad/native-inputs/manifest.json`:

1. **Batch 1** (schema, module, `🚦️ready/🟦️.ts`, readiness test). These land together, because the module drops the old exports the readiness module imports.
2. **Batch 2** (vectors, oracle, module test).
