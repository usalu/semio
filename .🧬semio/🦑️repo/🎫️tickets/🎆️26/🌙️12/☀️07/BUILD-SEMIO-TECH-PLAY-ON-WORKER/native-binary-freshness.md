# Native `repo` binary freshness on fleet workers

## Findings

1. **No source identity in the binary.** `repo --version` prints the launcher line, the runtime and `implementation 0.1.0` (the `package.json` version of the repo product). No `build.rs` embeds a source digest (the four `build.rs` files embed schemas and verb tables only). The only identities are binary identities: `~/.local/share/semio/repo/installed.json` (`digest` of the published file, `source` path, `mode`), `dispatch-native.json` (generation and frontend digest) and `.semio-artifact.json` (owner and file names). None says which Rust sources the binary was compiled from.
2. **Nothing detects a stale native binary.**
   - Sealed promotion (`📚️library/🏗️build/🏛️sealed`) seals the TypeScript closure (stamp, `promotions.jsonl`) and the Rust drift reader (`🌳️drift/🦀️.rs`) only compares that TS closure with its receipt. A promotion never replaces the native binary (also stated in `cargo-native-start-grant.md`).
   - The installed entrypoint (`dispatch_installed`, `🧬️generation/🚪️dispatch/🦀️.rs`) only hands off to the generation recorded in the store; it compares binary digests, never sources. The launcher seed delegates to the sealed TS implementation and knows nothing of Rust.
   - Replica supervisor and fleet facts: the readiness role (`🛰️sidecar/🚦️ready`) has a stage `repo-mcp` (`repo run repo-mcp:install`) with `inputs: []`. Its digest is therefore constant, the stage ran once per machine (`first-run`) and the schema comment says the digests are "never the code of the build, so ordinary landings leave every stage current". This is the gap: Rust landings could never reach a worker. The only reactive path (`staleLauncherPatterns`) matches the refusal texts of an old launcher and sends the loop back to stage `native`; "Repository Cargo cannot start natively" is not among them and `native` does not install the Rust command anyway.
   - `fleet status` shows sealed implementation facts and code freshness of TS processes, nothing about the native binary.
3. **Designed path to a fresh binary.** Only a self-rebuild: `repo run repo-mcp:install` (build with the Cargo gate, publish through `--semio-publish-*`, activate a generation), run by hand or by the readiness stage `repo-mcp`. There is no fleet artifact distribution and no store restore of the binary (build artifacts are per machine; `repo-mcp:build` is `driver-owned`, its freshness is Cargo's own).

## Design

Install tied to landing, by the existing readiness mechanism, so no new loop and no compat layer:

- New schema constant `NativeSourceInputs` (readiness schema): roots `🧰️framework/🔨️modules` and `🧰️framework/🛍️products/🦑️repo`, top-level `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`; files `*.rs`, `Cargo.toml`, `Cargo.lock`, `build.rs`, `🔣️.json` and `.json` below `🧬️schema` / `📖️texts` (the data the crates embed with `include_str!`); skipped `node_modules`, `target`, `.cache`, `.git`, `🗑️generated`; listing cached 30 s.
- The stage `repo-mcp` carries `nativeSourceInputs: true`. Its inputs are measured at runtime like `dependencyInputs` (content hash with a stat-stamp memo, so after the first pass only a directory walk of about 17,000 files, 0.3 s, is paid per listing). Only the digest of stage `repo-mcp` moves with a Rust landing; the other stages stay current.
- Result on a worker: a landing that changes a Rust source changes the digest, `ready.json` shows reason `inputs-changed`, the loop runs `repo run repo-mcp:install` under the memory gate, the lease, nice 10 and the back-off already declared, Cargo no-ops when the change was irrelevant to the binary (over-triggering costs one Cargo planning pass, not a compile). The recorded digest is the one read before the stage starts, so a landing during the build reruns the stage.
- Every worker rebuilds once after this lands (the stage digest changes shape).

## Not done (stated honestly)

- No dispatch-time check: between landing and reinstall (minutes to a compile) the stale binary still runs. A hard bypass needs a build-time embedded source identity plus a cheap tree identity at dispatch and was not safe to add without a full native rebuild of the CLI crate; the recommended follow-up is to have the installer write the measured `NativeSourceInputs` digest into `installed.json` and let `dispatch_installed` refuse natively handled Cargo verbs with a bilingual "native command is behind the tree, run `repo run repo-mcp:install`" and fall back to the sealed path, using the same list.
- Data embedded from outside the declared directories (a `.json` elsewhere) does not move the digest; add its directory to `dataDirectories`.

## Files

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json` (constant, stage flag)
- `.../🚦️ready/🦀️native-source/🟦️.ts` (new, listing)
- `.../🚦️ready/🟦️.ts` (stage type, hashing, measure)
- `.../🚦️ready/🧪️tests/🦀️native-source/🟦️.ts` (new tests)

## Tests

`repo test-file .../🚦️ready/🧪️tests/🦀️native-source/🟦️.ts`: Rust, lock and schema changes move only the `repo-mcp` digest; a `.ts` file or a test fixture json does not; the listing is sorted, skips build output and links and tolerates absent roots; only `repo-mcp` has the flag. Result recorded below.

## Addendum: "installer reports success but ~/.local/bin/repo is unchanged"

Not a delivery failure. `~/.local/bin/repo` is a frozen **dispatcher** (digest 2c5477..., kept by `dispatch-native.json`). A build is delivered as a new generation: `~/.local/share/semio/repo/current.json` now points to `g/c1810e6a...` whose `repo` (61a490cd..., 216157384 bytes, 15:09) contains the new "the registered Cargo tool" text; the dispatcher (`dispatch_installed`) execs the active generation's frontend. Proven: `~/.local/bin/repo doctor` runs as process `~/.local/share/semio/repo/g/c1810e.../repo doctor`. Checking `strings` of the public file is therefore the wrong test.
The real gap was that the installer's success line named only the dispatcher. Fix: `nativeRepoActiveFrontendV1` (`💻️client/🔌️mcp/📥️installation/🟦️.ts`) reads the pointer, hashes the active generation's frontend and refuses unless it matches both its receipt and the built digest; the success line now names generation, digest and path. Test: `🧪️tests/🟦️.ts` (new case; existing install test injects a stub); 7 pass directly with bun. Because the dispatcher is frozen, the readiness fix above (reinstall on Rust landings) is exactly what delivers fresh native code.
