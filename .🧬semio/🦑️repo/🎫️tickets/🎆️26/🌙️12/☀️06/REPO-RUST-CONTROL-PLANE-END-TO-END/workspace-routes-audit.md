# 🧭️ Workspace Routes Audit: TS to Rust Port Order

Read-only audit. Registry: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🗂️registry/🔣️.json`. LOC = line count of the entry module plus local `.ts` imports followed to depth 3 (shared modules are counted under every id that uses them). Tool hits are literal string matches in that closure and are noisy. Difficulty: S, M, L, XL.

Registry has 25 root commands. The 22 requested ids plus `test`, `bench` and `build` (not requested, listed for completeness).

## Per-id inventory

| id | TS entry (under `🎛️commands/` unless noted) | LOC | What it does | External tools (literal hits) | Rust equivalent | Difficulty | Agent doc uses |
|---|---|---|---|---|---|---|---|
| repo | `📚️library/🏗️build/📜️script.ts` | 37.5k | Build router (run, graph, cache, tools, dependencies) | cargo, git, nx, bazel, bun, playwright, storybook, vite | Yes: `⌨️cli` entrypoint routes `repo`; 30 of 35 build ops native (dispatch-map.md) | XL | 0 |
| build | same as repo | 37.5k | Workspace slice builds | same | Partial (native handlers; stage/graph/show/inputs/reset still bun) | XL | 0 |
| os | `🧩️os/🟦️.ts` | 6.3k | Headless OS studio, workflow compute | cargo, git, nx, bun | Partial: `os` verb in cli; runs through cargo already | S-M | 0 |
| semio | `🧩️os/🟦️.ts` (shared with os) | 6.3k | inspect, verify, open, convert `.semio` | cargo, git, bun | Same as os | S-M | 0 |
| components | `🚀️release/🟦️.ts` | 22.4k | Describe, iterate, prove plugin components | cargo, nx, bazel, bun, tar | Name hits only | L | 0 |
| examples | `📚️examples/🟦️.ts` | 14.3k | List and verify plugin example units | rustc, git | Name hits only | M | 0 |
| setup | `🔧️setup/🟦️.ts` | 17.1k | Provision deps, tools, native stores | cargo, nx, bazel, cmake, ninja, npm, python3, trunk, ssh | Partial (`setup` name in cli; bootstrap-heavy) | L | 1 (`setup git`) |
| agents | `🤖️agent-clients/🎮️command/🟦️.ts` | 3.1k | Write or check MCP config of agent clients | none | Likely: `🔌️mcp-verb`, `🪝️hooks` crates exist | S | 0 |
| dev | `🛠️dev/🟦️.ts` | 60.3k | Hub, playgrounds, storybook, time-travel, mcp stdio os | cargo, nx, bazel, cmake, bun, tsc, playwright, storybook, vite | Name hits only (dashboard crate is a separate Rust binary) | XL | 0 |
| generate | `🏭️generate/🟦️.ts` | 18.4k | Regenerate config, taxonomy, plugin glue, scale fixture | cargo, nx, bazel, bun | Name hits only | L | 0 |
| scale-fixture | `🧱️scale-fixture/🟦️.ts` | 9.1k | Check seeded 50x50 fixture against generator | cargo, nx, bazel, bun | `scale-fixture` name hits only (2) | M | 0 |
| new | `🏗️authoring/🎮️command/🟦️.ts` | 19.8k | Scaffold artifact, standard, subset, mutation | cargo, git, tar | Name hits only | M | 0 |
| schema | `🧬️schema/🟦️.ts` | 25.4k | Schema catalogue, invariant checks, index | cargo, git, npm, bun | Yes, large: `🔨️modules/🧬️schema` Rust crates (validator, registry, derive) | L | 0 |
| lint | `🧹️code-style/🟦️.ts` | 10.5k | Code style checks | cargo, nx, bun, prettier | Name hits only (rustfmt/clippy outside) | M | 0 |
| format | `🧹️code-style/🟦️.ts` (shared with lint) | 10.5k | Format workspace | cargo, nx, bun, prettier | Same as lint | M | 0 |
| verify | `✅️verify/🌳️root/🟦️.ts` | 26.7k | Runs verification lanes and gates | cargo, git, nx, bun, tsc, eslint, rustfmt | Name hits only | L | 0 |
| stdio | `🗄️stdio/🟦️.ts` | 13.9k | Stdio ledger and structural gates | cargo, git, nx, bun | Name hits only (22) | M-L | 0 |
| release | `🚀️release/🟦️.ts` (shared with components, publish) | 22.4k | Compile release generation of components | cargo, nx, bazel, bun, tar | Name hits only | L | 0 |
| publish | `🚀️release/🟦️.ts` | 22.4k | Publish os-hub, os-mcp | cargo, nx, bazel, bun, tar | Name hits only (37) | L | 0 |
| cpp | `🛠️cmake/🟦️.ts` (under `🏗️build/`) | 3.3k | Configure, build, test C++ presets | nx, bazel, cmake, ctest, ninja, python3 | None | M | 0 |
| clean | `🧼️workspace-cleanup/🎮️command/🟦️.ts` | 33.1k | Remove generated test state and marked output | cargo, git, npm, nx, bun, tar | Name hits only (19) | L | 4 (`clean`, `clean --dry`, `clean empty-folders`, `clean marker-only-folders`) |
| micro-commit | `📝️commit/🟦️.ts` | 6.4k | Write micro-commit templates from staged index | git, docker | Partial: `🌳️git` version-control provider crate; `micro-commit` name hits (2) | M | 3 (`micro-commit diff`, `micro-commit prepare`, plus `setup git` mention) |
| commit | `📝️commit/🟦️.ts` (shared with micro-commit) | 6.4k | Bundle micro-commits into signed squash commit | git, docker | Partial: same as micro-commit; `commit` name hits (135) | M | 5 (`commit log`, `commit diff`, `commit analyze`, `commit check`, `commit prepare`) |
| test | `🧪️test/🚦️root/🟦️.ts` | 8.1k | Repository test platform (`test <phase> [level]`) | cargo, nx, bazel, cmake, bun, storybook, python3 | Partial: `🏃️test-runner` Rust crate exists | M-L | 0 |
| bench | `🧪️test/🟦️.ts` | 24.4k | Repository benchmarks | cargo, nx, bazel, bun, esbuild, wasm-pack | Partial: `🏗️build/📏️incremental/🏎️bench` Rust | L | 0 |

Notes:
- `os`/`semio`, `components`/`release`/`publish`, `lint`/`format`, `commit`/`micro-commit`, and `repo`/`build` each share one entry module, so porting one entry ports two ids.
- `cpp` entry is a thin router; its LOC is mostly `🏃️execution` (CMake runner).

## Agent usage (SKILL.md, AGENTS.md, CLAUDE.md)

Invocation form in skills is `repo ./📜️script.ts <id> ...`, not bare `repo <id>`.

- commit: 5 mentions (`.agents/skills/commit/SKILL.md` lines 66, 74, 79, 84, 94)
- clean: 4 mentions (`.agents/skills/clean/SKILL.md` lines 18, 24, 32, 48)
- micro-commit: 3 mentions (`.agents/skills/micro-commit/SKILL.md` lines 34, 42, 122)
- setup: 1 mention (`setup git`, micro-commit SKILL.md line 122)
- No other id appears in any agent doc. CLAUDE.md and AGENTS.md mention only `repo dashboard` and `repo mcp`, which are not workspace routes.

## Ranked port order

Score = agent usage first, then low difficulty, then LOC.

1. commit + micro-commit (shared module, 6.4k, M, usage 8)
2. clean (33.1k, L, usage 4) - high usage, large; port its deletion rules with dry-run first
3. agents (3.1k, S, usage 0) - cheapest win; MCP config writer
4. os + semio (6.3k, S-M, usage 0) - already drives cargo
5. cpp (3.3k, M, usage 0) - thin router over CMake
6. scale-fixture (9.1k, M, usage 0)
7. setup (17.1k, L, usage 1) - needed for dependencies and tools; port early if `setup git` is needed by agents
8. lint + format (10.5k, M, usage 0)
9. new (19.8k, M, usage 0)
10. examples (14.3k, M, usage 0)
11. stdio (13.9k, M-L, usage 0)
12. test (8.1k, M-L, usage 0)
13. verify (26.7k, L, usage 0)
14. schema (25.4k, L, usage 0) - Rust schema crates already exist
15. generate (18.4k, L, usage 0)
16. components + release + publish (22.4k shared, L, usage 0)
17. bench (24.4k, L, usage 0)
18. dev (60.3k, XL, usage 0)
19. repo + build (37.5k shared, XL, usage 0) - native routing already exists for 30 of 35 ops; remaining stage/graph/show/inputs/reset are the last gap

## Caveats

- LOC counts whole files and includes shared modules, so totals overlap across ids.
- Tool detection is literal-string based. Entries such as rustc and clippy appear broadly because the shared library references them, so treat the tool column as indicative only.
- Dispatch map (`dispatch-map.md` in this ticket) states the workspace route still runs bun for all 22 workspace ids listed there.
