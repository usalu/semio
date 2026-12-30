# Slice 11, part A: native owner commands in the engine (23 Dec, reading only)

## Answer

- The engine does not need a second implementation of the wrapper. It can start the same command TypeScript starts and give it the authority envelope the wrapper asks for. `direct_envelope.rs` (`5-run`) already issues such an envelope for orchestration; the native-owner shape is a sibling of it. `build`, `check` and `test` then run through the same code as today.
- Replacing the wrapper with `repo cargo` directly is **not** equal today: publication of build artifacts exists only in TypeScript.
- The absolute workspace path is **not** made relative anywhere before the key is formed. Equal checkouts never share an entry for a wrapped target.

Paths below: `L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, `B` = `L/🏗️build`, `Q` = `B/🗂️queries`, `S` = `B/🔧️tools/🐙️semio`, `O` = `L/⚡️caching/📦️artifacts/📋️native-orchestration/🟦️.ts`, `T` = `B/📥️caller/🎫️task/🟦️.ts`. Line numbers are the live tree's.

## 1 and 2. What runs, and what Rust has

The command of a wrapped crate target is `repo "<cargo script>" native owner-command --manifest <m> --cwd <d> -- "repo" "<absolute cargo script>" "native" "cargo" "<verb>" "--manifest" <m>`.

| Point | TypeScript | Rust today | Missing for the engine |
| --- | --- | --- | --- |
| Entry | `L/⚡️caching/🦀️cargo/📜️script.ts:11` registers `native`; `O:102` `owner-command` | engine `steps()` starts a text through the runtime shell (`Q/direct_engine.rs`), `ownerArguments` stops the append (`S/🚀️exec/🦀️.rs:158`) | nothing: start the command as declared |
| Arguments, forwarded words | `T:19` effective = `forwardAllArgs===false` ? none : `execution.args` + task args; `T:42` puts them on `command.arguments` of the capabilities; `T:49` puts them in `SEMIO_OWNER_ARGUMENTS`; `O:103` wrapper reads them (`consumeOwnerArgumentsV1`, `B/📤️arguments/🟨️.mjs:85`); `O:106` requires capabilities argv = argv after `--` + forwarded | `engine::Task.args` holds the request's words for selected tasks | compute `effective`, set `SEMIO_OWNER_ARGUMENTS`, put it on the capabilities |
| Authority | `O:103,106` `NativeOwnerCapabilities`: `buildMode`, `repositoryRoot`, `codeRoot`, `artifactDirectory`, `command`, `transport`, `child`, `network`, optional `cargoExecutionBackend`; manifest, cwd, program, argv and `CARGO_TARGET_DIR` must match | `Q/direct_envelope.rs:25,53,62` issues tool, roots, mode, artifacts, `transport`, `child`, `network` from the same policy file, and refuses inherited or foreign authority | a second envelope shape with `command`; per task, not per mode |
| Inherited envelope | `S/🔌️backend/🟦️.ts:173` derives the task's authority from the caller's | `direct_envelope.rs:25` keeps an inherited envelope unchanged, which has no `command` | first cut: a native task under an inherited envelope steps aside (`caller`); deriving comes after |
| Environment | `S/🔌️backend/🟦️.ts:91,96` task env, `SEMIO_BUILD_TOOL`, task names, Cargo directories; `T:35` canonical `CARGO_TARGET_DIR`, `CARGO_BUILD_BUILD_DIR`, mode, `CARGO_NET_OFFLINE`; `T:47-48` removes capability variables | `steps()` and `Caller::apply` set the same names | compare the two environments by test |
| Working folder | wrapper `cwd` is `"."`; child runs in `--cwd` (`O:127`) | `command::directory` | nothing |
| Owner policies | `O:110-124`: manifest needs package or workspace; `SEMIO_CARGO_ARTIFACT_POLICY`, `SEMIO_CARGO_TEST_POLICY(_IES)`, `SEMIO_EXACT_CARGO_PREPARATION`, wasm policy | inside the wrapper | nothing (the wrapper does it) |
| Cargo execution backend | `T:42`, `L/🏃️process/🦀️cargo/🏃️execution/🟦️.ts:51,65`: only for a manifest that declares `package.metadata.semio.cargo-execution` (7 manifests) | none | step aside for those 7 |
| Lanes, leases, broker, profile | child: `check`/`test` call `runCmdStatus("cargo")` (`O:144`), relayed (`L/🏃️process/🟦️.ts:241`) into the compiler lane (`O:37-48`); `build` calls `buildRepositoryCargoArtifacts` (`O:141`) | the native route `repo cargo` has lanes, broker, capture, test policy (`B/⌨️command/🦀️cargo/🦀️.rs:38,207`) | nothing inside the child; see "why not direct" |
| Capacity | child borrows the run's grant | `direct_grant.rs` holds one grant and hands its environment to children; `5a`, `6`, `6b` shape and parallel runs | nothing expected; prove that a nested Cargo admits nothing twice |
| Generated sources | prepared before Cargo through `SEMIO_EXACT_CARGO_PREPARATION` (`O:122-123`); generator targets are graph dependencies | engine runs dependencies first | a closure is all or nothing: a generator dependency the engine refuses keeps the crate with TypeScript |
| Claims, cache | wrapper has none of its own | engine scheduler: single flight and store (`S/🏁️scheduler/🦀️.rs`) | nothing |
| Receipts, outputs | leaves declare `outputs: []`; `build` publishes compiler artifacts and records a store receipt (`L/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts:169-176`); `build` is `cache: false` | task receipt start and settle (`S/🚀️exec/🦀️.rs`) | nothing (the wrapper's child publishes) |
| Cancel, deadline | `O:125-127` child deadline (4 h, 1 h idle), owned process tree, `signal` | `S/🚀️exec/🦀️.rs:233` owned tree, ends and then kills; `:275` | prove that the tree reaches `cargo` and `rustc` |
| Exit code | a failed Cargo throws (`O:145`), so the wrapper exits 1, not Cargo's 101 | run exit is the outcome, 1 (`S/🏁️scheduler/🦀️.rs:473-480`) | nothing |
| Messages | progress lines to stderr (`O:127`); refusals are English only (`O:104-145`) | engine failure lines in en/de | nothing; the English refusals are a follow-up |

### Why not call `repo cargo` directly

- `build`: publication (`publishedCargoArtifactDirectoryV1`, store receipt) is TypeScript only. I found no Rust source that publishes these artifacts.
- `test`: the wrapper sets the test policies and the cargo preparation before the child; I did not show that the Rust route derives the same ones from nothing.
- `check`, `test`: exit codes would be Cargo's (101) instead of 1.
- Declared targets run the owner's `📜️script.ts`, which needs the envelope anyway.

It stays a later step for speed, per verb, each with its own proof. The cost of the wrapper is two or three Bun processes per executed task; a cache hit starts none.

## 3. The absolute workspace path

Not relativized, in either language:

- TypeScript `bindBuildCommandV1` makes the script word absolute (`B/📤️arguments/🟨️.mjs:62`); `declaredNativeOwnerCommandV1` copies it (`:68`). The process-context wrapper does the same (`B/🕸️graph/📥️inference/🧱️project-assembly/🟨️.mjs:446-449`).
- Rust `native::bind` does the same (`B/🕸️graph/🏭️native-producer/native.rs:95-113`), used at `targets.rs:330-339`.
- The key hashes `execution` as it is: `S/🏁️scheduler/🟦️.ts:245`, `Q/direct_engine.rs:314`, `S/🔑️action-key/🧮️digest/🦀️.rs:94`.
- `root-rebase` only moves script paths from a source lane to the current root; they stay absolute. The projection's `portable()` refuses closure tokens only.

This rests on the code. I found no readable sealed generation on this machine to look at.

Small case: the `check` leaf of `declared-crate.json` (`7d`), two checkouts, same files, key framed as `action_key` does (framing redone in Python, one dummy file row):

```
/Users/a/semio  8324b87ca010e767c9c86bd5879df6f62a938428bf83cde902b9117372ddcf86
/Users/b/semio  a9c535dca80fe9038fd40d569a80159f470d0260340ca2f33b35c14728fddbde
```

Fix, at the producers, so the sealed graph itself is equal too:

- Write the script word as `{workspaceRoot}/<path>` in `command` and `nativeOwnerCommand.arguments`, both wrappers, TypeScript and Rust. Absolute `bound.script` stays for reading files during inference.
- `command` needs no consumer change: both engines already expand `{workspaceRoot}` (`S/🚀️exec/🟦️.ts:44`, `S/🚀️exec/🦀️.rs:91`). Expansion writes forward slashes (Windows).
- `nativeOwnerCommand.arguments` is expanded where it is read: `T:42`, the Nx plugin's `issueNativeOwnerInvocationV1`, the Bazel executor, the new Rust envelope. The other readers found by search (`📸️snapshot/🏃️execution`, `root-rebase`, `🦀️test-rust` retained worker) need checking; lane rebasing becomes unnecessary for these commands.
- Rejected: replacing the root inside the two key functions. It is one line each, but it rewrites arbitrary text and leaves the graph different per checkout.
- `native.rs` is edited by turn 17 (`driver/wire.py`), so the Rust half comes after turn 17 or is turn 17's.

## 4. Order of serving, what steps aside, proof

Cut 1: crate leaves `build`, `check`, `test` and declared targets wrapped by the native wrapper, from a sealed graph, when the whole closure is servable. This is the bulk: the 4,089 crates without `📋️project.json` alone have up to about 12,000 leaves; the declared `build`/`check`/`test` reaching a driver are 558 (static walk, estimate).

Keep stepping aside:

| What | Why |
| --- | --- |
| 7 manifests with `cargo-execution` | backend not issued in Rust |
| native task under an inherited envelope | derivation of authority not written |
| process-context wrapper (`owner-command`, `ownerArguments` without `nativeOwnerCommand`) | other wrapper, other authority; next candidate, same mechanism |
| `rustUnit`, orchestration, `forward` dependencies, non-string `env`, `repo-exec` | refused today for their own reasons |
| remote cache configured, external inputs, watch | as today |
| any closure with one of these | all or nothing |

Unknown: how many crate closures contain a generator dependency that is itself process-wrapped. That number decides how much cut 1 really serves; it needs one inference of the real tree (not allowed now).

Proof, one shared case file, TypeScript semio backend against the Rust engine on a made-up workspace with stand-in wrapper and script (no Cargo, no compiler):

| Property | Case |
| --- | --- |
| envelope | stand-in prints `SEMIO_SCRIPT_PROCESS_INVOCATION`; equal except deadline and root; the real `readNativeOwnerCapabilities` and the check of `O:106` accept the Rust one |
| environment | stand-in prints the named variables; equal |
| forwarded words | none, some, `forwardAllArgs: false`, declared `args`; same child argv |
| exit code | child 0, 1, 101; same task status, code and run exit |
| outputs | `outputs: []` restores nothing; receipt start and settle equal |
| cache key | same definition gives the same key in both engines; second route hits the first route's entry; two roots give one key (after the fix of section 3) |
| claims | two concurrent runs, one execution |
| cancel | stand-in with a grandchild; both ends, no survivor, exit 130 |
| real wrapper | one run of the live `owner-command` with a stand-in child, TypeScript only, to show the Rust envelope passes its checks |

On real targets afterwards (needs the build slot): one `check` of one small crate through both routes, compare key, exit code and that the second route hits.

Not shown by reading: that the nested Cargo takes no second grant; that the TypeScript and Rust key binaries give equal keys for this `execution` (the framing is meant to be equal); Windows.

## Cut 1 as written: `11-owner-commands.patch` (23 Dec)

Order: after `6b`, `7-owners`, `7a`, turn 17, `7b`, `7c` (`7d` optional). Since the review corrections it **needs `7b` and `7c`**: they rewrote lines of `direct` that it touches. Nothing of it was compiled.

What it does: a task with `nativeOwnerCommand` and `ownerArguments` is served. Its command starts as declared; `SEMIO_OWNER_ARGUMENTS` carries the handed words and `SEMIO_SCRIPT_PROCESS_INVOCATION` the native-owner envelope. The wrapper's inline refusal moved into `nativeOwnerCallerHoldsV1` (same conditions), so the test asks the real check.

Steps aside, beyond the table above: `cargo-execution` (also an unreadable or oversized manifest), `caller` (inherited envelope), `contract` (the live `directRun` rules, the resource policy or the capabilities schema differ from the compiled ones; checked in `serve` for every task, as the literal-script route does).

The executing tool: `SEMIO_BUILD_TOOL` is now set for every step, named or not, on both native routes, as TypeScript sets it (`Site.named` is gone; `direct-route.json` and a TypeScript case compare the environment).

### Runtime answers

The two global runtime lines (`bun -- --version`, `node -p platform+arch`) are answered without starting anything (`directRun.runtimeAnswers`). Without this every cache hit of a crate `check` or `test` would start Bun to form its key.

**Byte proof (23 Dec, arm64 Mac).** TypeScript's `semioRuntimeOutputV1` ran the two real lines once. It takes stdout only (stderr, where `repo` prints its run record, is discarded) and `trim()`s it. Values that enter the key:

| Line | Value | UTF-8 hex |
| --- | --- | --- |
| `repo tools exec --light bun -- --version` | `1.4.2` | `312e342e32` |
| `repo tools exec --light node -- -p "process.platform.concat(process.arch)"` | `darwinarm64` | `64617277696e61726d3634` |

Raw stdout was each value plus one `0a`. The shared case (`direct-owner.json` `answers`) holds the printed bytes; Rust compares its answer with their trim, the TypeScript test feeds the same bytes (plus stderr noise) through `semioRuntimeOutputV1`. The test does not run the real lines, because no test may touch the real repository.

**Another architecture (Rosetta).** `std::env::consts::ARCH` is what `repo` was built for. An x86_64 `repo` on an arm64 Mac starts an arm64 `node`, which prints `darwinarm64`, so the constant alone would be wrong. The engine therefore resolves the `node` that `repo tools exec` would start (`tools::located_tool`), reads the processor from its Mach-O, ELF or PE header and answers only when it equals its own. A universal binary, a script shim, an unreadable file or a disagreement runs the line. `SEMIO_TOOL_NODE`, `SEMIO_TOOL_BUN` or `SEMIO_RUNTIME` set, or an unreadable pin, also runs it.

Run (scratch mirror, pinned Bun): `direct-owner.test.ts` 7 pass (77 expects), `direct-run` 3, `direct-envelope` 1. `📬️test-body` (wrapper bodies) has the same 6 pass, 4 fail with the edited and with the live sources; the 4 fail in the mirror for missing files. Rust: `rustfmt` parse only.

Unproven:
- All Rust, including `direct-owner.rs`.
- `located_tool` resolves with the search path of the engine process; a `node` found differently by the started line, with another processor, would not be seen.
- TypeScript judges the *expected* envelope of the case file; that Rust produces it is `direct-owner.rs`.
- A target whose inputs name toolchain lines (`rustc -vV`, `cargo --version`, `node --version`) still starts Bun on a hit. `count-steps-aside.ts` counts them; crate leaves as in `declared-crate.json` name only `nativeSources` and command groups.
- The real wrapper through the engine, the nested Cargo taking no second grant, Windows. `cancel` in Rust is Unix only.
- `direct-owner.test.ts` reads `nx.json` for the two lines; `9b` leaves them.

## Cut 1a: `11a-relative-commands.patch` (23 Dec)

After `11`. The TypeScript producer names an owner wrapper's script from the working directory (`./📜️script.ts`, `../../…`), so one declaration has one text and one action key in every checkout.

**Not `{workspaceRoot}/…`:** Nx accepts that token only at the start of an option string and throws otherwise (`resolveNxTokensInOptions`, asserted in the new test). Relative words need no expansion in any reader.

| Reader | Effect |
| --- | --- |
| `selectCargoExecutionOperationV1` | changed: a declared `{workspaceRoot}/…` word also matches the path that names the same file from the command's directory |
| `callerSourceCommandArgumentsV1` | changed: resolves a relative script against the working directory, and rewrites it only when the caller's source is elsewhere |
| `projectSnapshotExecutionV1` | leaves relative words as they are (asserted) |
| root rebase | leaves relative words as they are (asserted) |
| retained `test-rust` worker | unaffected: it issues its own command at run time, its argument is a request text, not a graph word |
| Nx caller, `buildTaskEnvironmentV1`, Rust envelope | pass the words through |

Run: the new `📤️arguments/🧪️tests/🧳️two-checkouts` 5 pass (107 expects), `direct-owner.test.ts` 7 (new key in the case), source-path 5, Cargo execution 25. The producer's two edited lines were parsed, not run: no inference.

Rust half: `11a-for-turn17.md`. Both halves go live together. Follow-up, not done: once both are live the absolute-word branches of the snapshot projection and the root rebase have no producer left.

## Count, for the quiet window

`bun --no-install count-steps-aside.ts <checkout> <generations directory | graph.json>`; `--case count-steps-aside.case.json` checks it. It counts closures that reach a process-wrapped owner (by target name, with the most blocking tasks) and, per runtime line, the cached targets that declare it themselves or only through dependencies, and whether the line is answered without a process. Run on the case and on a synthetic sealed directory only, never on the real graph.
