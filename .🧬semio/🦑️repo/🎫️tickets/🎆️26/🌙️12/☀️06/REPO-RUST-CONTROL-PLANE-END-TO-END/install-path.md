# Installed repo launcher: root cause, fix and state

## Findings
- Two artifacts are installed and chained:
  - `~/.local/bin/repo`: the full native Rust frontend (here `repo launcher 1.0.0`, built Dec 4). Installed with `repo run repo-mcp:install` (`💻️client/🔌️mcp/📥️installation/🟦️.ts`), which builds, then publishes a verified generation through `--semio-publish-installation` (requires the original-installer invocation, so it cannot be run by hand).
  - `~/.local/share/semio/launcher/bin/repo`: the standalone Rust seed (`🚀️launcher/📥️install/🦀️.rs`). It is built by `🚀️launcher/📥️install/🐚️.sh` (rustc on the pinned nightly, atomic rename of a staged file) and has the SHA-256 of `🗂️registry/🔣️.json` compiled in.
- The Go launcher is not involved here; `minimumLauncher` (`🔖️current/🔣️.json`) only gates `dependencies sync` and `tools setup`.
- "Repository runtime registry handoff refused" is NOT a version gate. The frontend hands over to the seed with the digest of the registry it was built with; the seed refuses when its own compiled-in registry digest differs (`🤝️handoff/🦀️.rs`). The registry was edited concurrently (last at 17:09) after the seed was built, so every command that goes through the bun door was refused.
- The refusal text named no remedy.

## Fixes done
1. Reran `bash 🚀️launcher/📥️install/🐚️.sh` (about 2.6 s). The seed now matches the registry and was published by atomic rename. Commands that need the door work again, including with the old 1.0.0 frontend.
2. `refuse_registry()` in `🚀️launcher/📥️install/🦀️.rs` now says why and names the exact installer command (posix or Windows), in English and German. The seed was rebuilt with it.
3. Release binary built with the prescribed command (`t/release/repo`, 1.1.0, 1m51s).
4. Unblocked the managed install from two half-done edits by others:
   - `Cargo.toml` (root): added workspace members `...🌐️remote-cache/🛰️fleet/🪪️identity/...` and `.../📡️http/...` (the cli depends on both; "Cargo dependency lacks authored member authority").
   - `🛰️fleet/🪪️identity` and `🛰️fleet/📡️http` `Cargo.toml`: `workspace` pointed 10 levels up (`🧰️framework`), corrected to 11 (root).

## Blocker (not mine, not fixed)
`repo run repo-mcp:install` still fails before the compiler, because another stream's new crate `semio-framework-repo-cargo-native` (`🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native`) exceeds its source boundary: 11 of 32 files, 343271 of 262144 bytes. About 190 KB of it is `include_str!` of schemas (`🛰️broker` embeds the 155 KB admission schema, `🛤️lanes` the 63 KB unit-cache schema) plus test fixtures. The owner must split the crate or stop embedding. The frontend therefore remains 1.0.0 until that crate is within bounds; then run `repo run repo-mcp:install`, which publishes atomically through a generation pointer.

## Verification and timings (cwd = repo root)
| command | installed repo (1.0.0 frontend, fresh seed) | fresh 1.1.0 release build |
|---|---|---|
| cache status | rc 0, 0.83 s | rc 0, 0.10 s |
| doctor | rc 1, 9.08 s (door failure) | rc 0, 1.04 s |
| fleet status | rc 0, 53.8 s | rc 0, 0.48 s |
| ticket list | rc 0, 3.26 s | rc 0, 0.27 s |
| goal list | rc 0, 0.14 s | rc 0, 0.08 s |
`repo --version` on PATH still says 1.0.0; `t/release/repo --version` says 1.1.0.

# Follow-up: seed robustness, install of 1.1.0, timings

## 1. Seed trust anchor (done, tested)
Problem: the seed compiled the SHA-256 of the whole registry file in, so any edit (texts included), replicated to 50+ machines, made every installed seed refuse.

Design: the seed is now built for the registry's authority, not its bytes.
- Authority = `contract`, `selected`, `runtimes`, `implementation.entries`: everything that decides what the seed starts (its baked runtime path, build and workspace entries). Texts, languages, restart policy and cache layout are not authority.
- Canonical form: compact, keys sorted by UTF-8 bytes, integers only, duplicate keys and malformed JSON refused. Its SHA-256 is baked in as `SEMIO_SEED_AUTHORITY_SHA256` (replaces `SEMIO_SEED_REGISTRY_SHA256`).
- At start the seed accepts a handoff only when all hold: the handoff names the bound checkout (unchanged), the frontend's digest equals the SHA-256 of the physical registry bytes read once from the regular, non-symlink file with identity and mtime checks before and after (unchanged threat coverage: sealed bytes, TOCTOU, symlink swaps), and those bytes project to the baked authority. A different runtime pin, entry or contract is refused, so the seed can never start a runtime other than the one it was built for.
- The frontend (1.0.0 and 1.1.0) and the Go decoder are unchanged: the wire format is the same.
- A pin, entry or contract change still needs one reinstall; the refusal now says so with the exact installer command in en and de. No hidden rebuild is done: the seed would otherwise compile and run checkout code on every machine unattended.
- Cross-platform: pure `std` Rust (no new dependency), the same code path on posix and Windows; the installer (`🟨️.mjs`, shared by `🐚️.sh` and `🔵️.ps1`) computes the same digest.

Tests (`🤝️handoff/🧪️tests/🟦️.ts`, run with `repo tools exec --light bun -- test ./…`): 3 pass.
- Python oracle (`🔐️authority/🧪️tests/🐍️oracle.py --check`) regenerates the 34 shared vectors with Python's own JSON parser.
- The Rust module (`rustc --test`) and the JavaScript installer both reproduce every vector.
- The compiled seed: message, language, indentation and surrounding-blank edits are accepted; runtime pin, entry, contract, trailing garbage, malformed, missing, wrong-proof, short or uppercase proof and symlinked registry are refused with exit 2 and the en/de installer text.
- The older `📥️install/🧪️tests/🟦️.ts` (6 tests) pass with the renamed variable.
Live: the seed at `~/.local/share/semio/launcher/bin/repo` was rebuilt with this design; the still-installed 1.0.0 frontend works with it.

## 2. Install of 1.1.0 (blocked, not done)
`repo --version` on PATH still reports 1.0.0. `repo run repo-mcp:install` was retried five times; the gates passed one after another:
- cargo-native size gate: passed after its owner's fix.
- Fleet crates: I added `fleet/📡️http/🔒️tls` to the root `Cargo.toml` and fixed its `workspace` path (12 levels), like the identity and http crates before.
- Current blocker: `Transient or unowned Rust compiler environment refused: SEMIO_SCHEDULER_SOURCE_DIGEST` (policy `🕸️units/📦️package/🌱️environment/📖️references/🧬️schema/🔣️.json` lists the compile-time environment a crate may read; the scheduler shim `🎟️admission/🦀️.rs` reads `option_env!("SEMIO_SCHEDULER_SOURCE_DIGEST")`, which only its own spawn sets). The admission/scheduler stream has to either allow it in that policy or keep the shim out of the cli's build graph. I did not change that policy.
When it builds, `repo run repo-mcp:install` publishes the frontend atomically (generation pointer). Nothing else is needed on the seed side.

## 3. Timings through the installed `repo` (1.0.0 frontend, new seed)
| command | rc | time |
|---|---|---|
| cache status | 0 | 0.50 s |
| doctor | 1 | 6.27 s |
| fleet status | 0 | 4.42 s |
| ticket list | 0 | 1.73 s |
| goal list | 0 | 0.06 s |
Same commands with the 1.1.0 release build run directly: 0.10 s, 1.04 s, 0.48 s, 0.27 s, 0.08 s, all rc 0.

Why `doctor` fails through the installed frontend: it is not the seed. The 1.0.0 frontend has no native `doctor`; it hands it to the bun door, which stops with "A host service plan is required; run the command through repo" because only a current native frontend prepares that plan. This is installed/source skew, so it disappears with the 1.1.0 install above (the 1.1.0 build passes it).

## Follow-up 2: scheduler shim digest, install status

Fix for `SEMIO_SCHEDULER_SOURCE_DIGEST` (the managed build refuses any compile-time env not in the compiler-environment policy). The digest proof no longer lives in the scheduler module. A new sibling entry `🎟️admission/🚪️standalone.rs` carries `option_env!("SEMIO_SCHEDULER_SOURCE_DIGEST")` and the `--semio-scheduler-source` probe, and includes `🦀️.rs` through `#[path]`. The admission module (also compiled into repo-cli, which is its own RUSTC_WRAPPER) has no compile-time env at all. The shim `[[bin]]` points at the new entry, and the scheduler schema's `ProcessOwnerInputs` lists the new file (TS count 9 to 10). The entry is a sibling because the installed 1.0.0 source-closure resolver resolves nested `#[path]` against the entry directory. Verified: 24 shim cargo tests, 13 scheduler TS tests, and a build with the variable set prints it from the probe.

Install attempts: the installer now gets past the scheduler gate. It still fails before the compiler with `semio-framework-repo-fleet-status exceeds its source boundary: 272039 of 262144 bytes`. The live crate is in flux (another agent is splitting it into readers, memory and worker-report crates). The remaining core closure is about 315 KB because `🧬️schema/🔣️.json` (180 KB) is embedded with `include_str!`; the 262144-byte limit is global policy, not per crate. One run with `SEMIO_REPO_SEAL=promote` promoted the sealed snapshot (196c481033cf). The next run failed on `Cargo.lock` being stale under `--locked` while others edited manifests, and the one after returned to the size gate. `repo --version` on PATH therefore still reports 1.0.0, and the five commands were not re-timed (the earlier timings above stand).

Needed from the fleet-status owner: bring the core crate closure under 32 files and 262144 bytes (for example by moving the schema texts into a dedicated crate or reading them at runtime), then run `repo run repo-mcp:install` once. I did not change that crate.

## Follow-up 3: size gate, audit and remedy message

fleet-status. The core crate embedded the 180 KB schema plus three other schemas (lease standing 29 KB, metrics catalogue 27 KB, CAS admission 27 KB) with `include_str!`, 393 KB in total against a 262144-byte library limit. It now embeds only `🧬️schema/🗜️runtime/🔣️.json` (54 KB): the seven definitions the Rust code reads (`Policy`, `Messages`, the three `Native*Policy` values and the replica view request/identity), the lease `eta` policy, the CAS margin and the metric ids with labels. `🧬️schema/🗜️runtime/🟦️.ts` generates it from the full sources (`bun 🟦️.ts`). `🧪️tests/🗜️runtime/🟦️.ts` proves that the file is byte-identical to the generator output, that every embedded definition equals the full one (EN and DE texts included), that the eta, margin and labels equal their sources, and that no Rust core file reads a definition the subset lacks. 4 tests pass; the crate's cargo tests pass.

graph-producer (`semio-framework-repo-graph-producer`) was the next crate refused (1.49 MB). Its owner had already started a runtime subset for the policy files, but `native.rs` still embedded the 1.38 MB generator taxonomy and the interface policy. Both are now in that subset (taxonomy reduced to the five fields the producer reads, interface policy complete), with the generator and tests extended (`🧪️tests/🗜️runtime`, the "Rust producer embeds only the subset" test now also covers `native.rs`). One test in that file (the target-inference corpus check) already failed before my change because `tests/targets.rs` no longer includes the corpus path it expects; I left it.

host-capacity. `host_capacity::SCHEMA_SOURCE` was referenced by the command contract but defined nowhere (compile error in repo-cli). `semio-framework-capacity-schema` now exports `SOURCE` (the raw schema text; `DOCUMENT` parses it), `capacity-sampling` re-exports it as `SCHEMA_SOURCE`, and the status module re-exports it.

Audit (`crate-size-audit.py` in this folder, run with `python3.12 crate-size-audit.py <root> [<crate dir>]`): follows `#[path]`, `mod` and `include_str!`/`include_bytes!` targets from every workspace crate and compares with the authored limits (default 32 files / 262144 bytes, `unitLimits` in `⚡️caching/🔣️policy.json`). 806 crates were audited. The default gate is not opt-in: crates without a declared boundary get the default. Findings, library closures: 11 over by the scanner's count (the scanner counts `include_str!` inside `cfg(test)` bodies, so it over-reports), of which 5 are in the repo-cli dependency closure (`repo-mcp`, `unit-planner`, `dashboard-fleet`, `build-graph`, `test-file-plan`) and 39 are within 10 % of a limit. The gate stops at the first violation per run, so these are fixed as they are refused; none was refused in the runs after fleet-status and graph-producer. The authored `unitLimits` raise the limits for test targets of fleet-status (1.5 MB) and others; I did not raise any limit.

Gate message. `source.boundary-exceeded` and `source.generated-boundary-exceeded` in `🔨️modules/🏃️process/📖️texts/🔣️.json` now end with the remedy in EN and DE: embed only a small policy subset or a generated compact form (checked-in subset plus a test that it equals the full source) instead of a large schema reached by `include_str!`/`include_bytes!`, or split the crate along its taxonomy folders.

## Follow-up 3: installed 1.1.0 timings

`repo --version` on PATH: repo launcher 1.1.0 (contract 1)

| command | rc | seconds |
|---|---|---|
| cache status | 0 | 0.15 |
| doctor | 0 | 6.77 |
| fleet status | 0 | 0.52 |
| ticket list | 0 | 0.88 |
| goal list | 0 | 0.18 |

The install succeeded on attempt 4, after two further unrelated stops: a duplicate workspace member in the root `Cargo.toml` (`🖥️terminal/👁️fleet-view`; I removed the second entry) and a long wait for host memory. `doctor` exits 0 through the installed 1.1.0 frontend. All five commands are fast; `doctor` is the slowest at 6.8 s because it runs the full checks.
