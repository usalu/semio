# 📓 Note plugin build, serve and test audit (2026-12-23 21:26 CET)

Read-only audit. No source edits, no compiles, no git-modifying commands, no processes stopped or started. Items marked **unverified** were not executed.

## 1. Health summary

- `repo show projects` and `repo show targets` **fail** on this machine: `graph: the native read of the sealed generation was refused (partition image rust is missing on this machine)`. Run id `20261223T202325996Z-36450-dc4dty`. Remedy named by the tool: `repo graph --graph-policy=fresh` (seals a graph, not run here) or `repo tools setup all`. Consequence: target names below are taken from ticket scripts and package manifests, not from the graph.
- `repo doctor`: blocked, 1 error. Graph-plan (pid 28632) waits 369 s for machine capacity (needs 4855 MB, spare memory -1265 MB above the 3276 MB floor). Warnings: `bazel`, `cargo-llvm-cov`, `cargo-nextest` are registered but not installed.
- `repo capacity status`: 7525 MB available of 16384 MB, floor 3276 MB, pressure normal, load 6.8, one `command` (pid 34961, PDF typecheck) waiting.
- `repo fleet status`: 2 running, 1 blocked, 1 waiting. 9 of 16 sources failed or timed out (0.4 s read limit).
- `repo fleet why-not-ready`: `The fleet store could not be read.`
- `--language` was not set (`SEMIO_LANGUAGE` unset). Pass `--language=en` on every repo call, or the command refuses.

## 2. Project and target names (from manifests and ticket scripts)

| Purpose | Name | Source |
|---|---|---|
| Note TypeScript package | `@semio-tech/note-note-js` (test target `@semio-tech/note-note-js:test`) | `🗿️artifacts/🗒️note/📦️packages/🟦️typescript/package.json` |
| Note Rust package | `@semio-tech/note-note-rs` (target `verify-note-empty-config-ownership`) | `🗿️artifacts/🗒️note/📦️packages/🦀️rust/package.json` |
| Note Rust crate | `semio-s-artifact-note-note` | `🗿️artifacts/🗒️note/📦️packages/🦀️rust/Cargo.toml` |
| Note plugin bridge crate | `🏭️bridge/Cargo.toml` (in plugin root) | `✏️s/🔌️plugins/🗒️note/🏭️bridge` |
| Plugin root project | `@semio-tech/note-plugin` (`:describe` target) | prior ticket status.md (unverified against graph) |
| Playground activation (guest wasm) | `@semio-tech/framework-os-dev:activate-note-react-dev` | `NOTE-PLUGIN-END-TO-END/📜️activate-note-react.sh` (unverified) |
| Playground dev serve | `bun ./📜️script.ts serve note react dev` in `🧰️framework/.../🧑‍💻dev/📦️packages/🟦️typescript` | `NOTE-PLUGIN-END-TO-END/📜️serve-note-react.sh` |
| Rust crate for check | `semio-s-plugin-note` (`--lib`) | prior ticket status.md |

The `.claude/launch.json` file has **no** note entry. The prior status says `note-react-attach` (6080) was added, but it is absent now. `staffage-site`, `volleyball-site`, `process3d-react`, `generation3d-*`, `bim-react`, `layout-react`, `wfc-*` and `draw-react-native` are present; none of them is note.

## 3. Commands

All commands must run from `/Users/ueli/Documents/semio` and need `--language=en` (or `SEMIO_LANGUAGE=en`). Commands marked **unverified** are from help text or ticket scripts and were not run.

**Native check (Rust, note crate):**
```
repo --language=en cargo check --configuration=prototype --lib <workspace>
```
`<workspace>` is not confirmed. Prior ticket used a bare `cargo check -p semio-s-plugin-note --lib` (9 m 39 s). Repo policy says use `repo cargo`. Alternatively `repo prelaunch @semio-tech/note-plugin` (unverified project name). Both unverified.

**Native unit tests, `semio-s-artifact-note-note`:**
```
repo --language=en test-rust semio-s-artifact-note-note::<module>::<test>
```
Per-test paths are the most reliable. Whole-crate form (`repo --language=en test-rust semio-s-artifact-note-note`) is **unverified**. The prior ticket's targeted run is the one the crate notes name: `set_active_example_loads_the_registered_demo_and_refuses_unknown_ids`, `set_fixture_json_replaces_document`, `semio_example_dsl_round_trips`, `command_from_action_round_trips_every_command_id`, `ink_wire_text_block_round_trips_into_the_composed_text_record`, `malformed_ink_event_batches_fault_instead_of_vanishing`. Last recorded baseline: 344 pass / 45 fail (2026-09-17), with 22 of the 45 failing on `interactive-job.catalog-authority` (registry-less `note_app()` harness). The ownership oracle script uses `repo test-rust`-equivalent `quick --lib` levels via `runArtifactRustTests`, which is **unverified** on this machine.

**Single TypeScript test file:**
```
repo --language=en test-file --dry-run <path>
repo --language=en test-file <path>
```
`--dry-run` first. Test file paths are under `🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/.../🧪️tests/`. Example: `✳️any/✏️editor/🪟️window/🧪️tests/🔬️ownership/🟦️.ts`. Both forms are **unverified** on this machine (test-file is in the help text).

**Quick typecheck on touched files (seconds):**
```
repo --language=en typecheck --no-importers <path>...
```

**Guest wasm activation (restage):**
```
cd /Users/ueli/Documents/semio && \
  CARGO_PROFILE_WASM_DEV_DEBUG=false NX_DAEMON=false SEMIO_RENDERER=react S_OS_PORT=6080 \
  zsh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️17/NOTE-PLUGIN-END-TO-END/📜️activate-note-react.sh"
```
This runs `bun nx run @semio-tech/framework-os-dev:activate-note-react-dev` (Nx underneath, not `repo run`). Repo policy says use `repo`, so the equivalent `repo --language=en run @semio-tech/framework-os-dev:activate-note-react-dev` is **unverified**. Alternative wasm build: `repo --language=en cargo build --configuration=prototype --target=wasm32-wasip2 --packages=<crate> <workspace>` (unverified).

**React serve, port 6080:**
```
sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️17/NOTE-PLUGIN-END-TO-END/📜️serve-note-react.sh"
```
Equivalent direct form: `cd "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript" && NX_DAEMON=false SEMIO_RENDERER=react SEMIO_VITE_HMR=0 S_OS_PORT=6080 SEMIO_PLUGIN=note bun ./📜️script.ts serve note react dev`. Supervised alternative (unverified): `repo --language=en serve start ...` (help lists `serve start|wait|status|list|logs|stop`). The URL is `http://127.0.0.1:6080/?plugin=note`.

**Browser probes (need a running serve on 6080):**
```
cd "<ticket>" && SEMIO_PROBE_OUT=note-interact-1 bun 🐍️note-interact-probe.mjs
cd "<ticket>" && SEMIO_PROBE_URL=http://127.0.0.1:6080/?plugin=note SEMIO_PROBE_OUT=note-boot bun 🐍️note-console-dump-probe.mjs
```
`<ticket>` is `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️17/NOTE-PLUGIN-END-TO-END`. Output goes to `🗑️generated/<SEMIO_PROBE_OUT>`. Probes are **unverified** on this machine. The interact probe uses 6080 and settles 15 s by default. Bun is at `~/Library/Caches/semio/runtimes/bun/*/bun`.

**Parse check:** `bun 🐍️parse-check.mjs <files...>` in the same ticket folder (unverified).

## 4. Durations and memory recorded in tickets (not re-measured)

| Operation | Recorded | Source |
|---|---|---|
| `cargo check -p semio-s-plugin-note --lib` | 9 m 39 s, under load (10:26 local) | NOTE-PLUGIN-END-TO-END status.md |
| Guest restage #1 | 32 min (load avg 170; component-dev 23 min) | status.md |
| Guest restage #2 | 11 min | status.md |
| Guest restage #3 | 2 min (idle machine) | status.md |
| Guest restages #4-#6 | not timed | status.md |
| Native targeted `cargo test -p semio-s-artifact-note-note --lib` | not timed (8/8 pass) | status.md |
| Single rustc for a large Semio crate | up to about 8 GB RSS (measured on `semio_s_artifact_stdio_pdf_model`) | memory note cap-parallel-rust-builds |
| Capacity reservation for PDF serve | `--memory=1024` (repo capacity run) | PDF ticket serve-pdf-native.sh |
| Graph-plan grants observed now | 2.2 to 4.3 GB each | `repo capacity status` |

Rule from the memory note: one cargo at a time on this 16 GB machine, wait when free memory is low. Use `top -l 1 -o mem` or `memory_pressure` to judge.

## 5. Remote fleet cargo

**Not usable right now.** Evidence from `repo fleet status --detail --section=workers` (timed out at 5 s, partial output):
- Ready but `withholds: tools, cargo, run`: g1-m03, g1-m08, g1-m10, g1-m14, g1-m16, g1-m20.
- Ready but stage `fleet-host` held: "the macOS grant of the machine is not settled": g1-m02, g1-m07, g1-m11, g1-m13, g1-m15, g1-m21. Stage native held on g1-m17, g1-m22.
- Preflight failures: `invalid process.source.unresolved-module` (g1-m02, g1-m22), `Held Cargo check failed with exit 101` (g1-m03), `Frozen native operation catalogue differs` (g1-m08), `could not compile semio-framework-repo-cache-custody` (g1-m14), `dependencies cache image needs 27890 MiB` (g1-m16).
- Offline or silent: g1-m05, g1-m06, g1-m12, g1-m19, plus 2 silent and 1 with no record (g1-m09).
- Host names `uelis-mini-6` / `uelis-mini-4` / `uelis-mac-mini` are duplicated (`repo fleet hostname apply` suggested; not run).
- Recorded offload stats: 25 370 offloaded, 11 001 refused, 19 568 fell back. The PDF ticket's preflight says `distribute` offload is a candidate only; nothing proved remote success.

Conclusion: keep cargo local.

## 6. Processes, ports and screens (observed 21:22 to 21:26)

**Ports listening (lsof -iTCP -sTCP:LISTEN):**
- 6090/tcp: bun pid 28632, command `service host run` (repo per-host graph service, not Storybook). The `os-shell-frames-native` launch entry also wants 6090, so it would conflict.
- 22977 sshd, 7000/5000 AirPlay, 49683 and 50781 claude helper. Not related.
- 6080 (note), 6260 (PDF), 6064 (draw), 6022, 6018, 6118, 6302, 6041-6045, 6060, 6061-6063, 6072, 6075, 6079, 6081, 6073: **not listening**.

**Screens:** `screen -ls` shows no sessions. Note serve `note-serve` from the prior ticket is **not running**.

**Relevant processes:**
- pid 28977: bun slice-worker (`--semio-role=slice-worker`), 118% CPU, 2.2 GB RSS, running 2 m 55 s.
- pid 29756: `repo typecheck --local --no-importers` for `framework/.../ui/elements` area, 1.6 GB RSS, 9.9% mem.
- pid 26913 / 26916 / 26938 / 27100 / 27101: `repo components describe stdio stdio-pdf --profile prototype`. This is the sibling PDF agent.
- pid 34961: waiting `repo typecheck --no-importers` on `🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END` (waiting for capacity).
- pid 28616 / 28618 / 28632 / 31972 / 31980: repo implementation runs under `.cache/repo/cache/implementation/...`.
- pid 26351: `repo dashboard daemon serve --root ...` (not used by the audit; repo dashboard is forbidden for agents).
- MCP servers: pids 9187 / 11143 / 11443 / 11812 / 27821 (`repo dev mcp stdio os`), and several `repo mcp` processes.
- Claude.app and Firefox helpers. Not relevant.

**No note serve, no note wasm restage, no note probe is running now.**

## 7. Sibling PDF agent: working commands and failures

The newest PDF ticket under `🌙️11` is `☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END`. `🌙️12` has no PDF tickets. The next is `🌙️11/☀️27/SPLIT-PDF-OUT-OF-THE-STDIO-DRAWING-EXPORT-AND-IMPORT-UMBRELLAS`, not inspected.

- Serve (native, port 6260): `sh .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/serve-pdf-native.sh`. This wraps `repo capacity run --memory=1024 -- repo tools exec --light bun -- serve-pdf-native.ts`. It creates a Vite middleware server with `S_OS_PORT=6260`, `strictPort` and `hmr: false`. Not running now.
- `launch.json` entry `stdio-pdf-react` points at the same script.
- Known failures in that ticket: `repo typecheck` waiting for capacity (pid 34961); `repo components describe stdio-pdf` in progress; `BUILD-HOLD` marker file (0 bytes, created 21:14 today) in that ticket's `🗑️generated` folder. Not touched; meaning unverified.
- Its preflight doc (`070a-native-preflight-1217.md`) says static inspection proved no compile failure, but native build and component build are the authority.

## 8. Disk

- Root `/`: 34 GiB free of 228 GiB (`/dev/disk3s1s1`, 28% used).
- `/System/Volumes/Data`: 34 GiB available, 84% used, 6.9 M inodes used.
- The PDF ticket's `🗑️generated` folder is about 500 MB. Repo cache floor is not reported (doctor cache area unknown).

## 9. Files changed in the last 7 days (mtime since 2026-12-16)

**Note plugin** (`✏️s/🔌️plugins/🗒️note`): 612 files (excluding node_modules and target). Most are `📌️.empty.md`, `.feature`, `🦀️.rs` and `🟦️.ts` files replicated on 2026-12-20 16:26 to 16:41. Latest substantive changes:
- 2026-12-22 04:11: `🗿️artifacts/🗒️note/Cargo.lock`, `🏭️bridge/Cargo.lock`
- 2026-12-22 04:08: `.../✳️any/🦀️.rs`
- 2026-12-22 03:02: `.../🔮️oracles/🔣️.json` (block, asset, ink, text, document, presence)
- 2026-12-20 16:26: `🦀️.rs` and `🐍️.py` tests under block, math, asset, ink, text, document, table, canvas, mutations, snapshot, diff, inferences, io/binary and sqlite; `🧪️tests/🧫️fixtures/🔣️.json`
- 2026-12-20 16:39: `🎬️demo-session/🖼️assets/🎮️.cmd.semio`
- 2026-12-20 16:41: `🧬️schema/*.proto`, `*.graphql`, `🗣️.dsl.semio` demo

**InkCanvasHost** (two copies, both within the window):
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost`: `🟦️.tsx` 2026-12-20 16:36; ink-overlays, ink-model, ink-host-state, ink-block-views, ink-session-state, ink-geometry, ink-pointer (and its handlers), ink-gestures, ink-document-ops, ink-edit-and-clipboard, stories at 2026-12-20 12:15.
- `🧰️framework/🛍️products/💻️os/📦️packages/🟦️typescript/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost`: 2026-12-20 09:01 (`🟦️.tsx`, ink-model, ink-block-views, ink-geometry, ink-document-ops).

## 10. Not verified

- `repo show projects` and `repo show targets` (refused by graph read).
- Any build, test, serve, probe or activation command above, including the 6080 serve.
- Whether `@semio-tech/framework-os-dev:activate-note-react-dev`, `@semio-tech/note-plugin:describe`, and the `semio-s-plugin-note` workspace path exist in the current graph.
- Current pass/fail status of the 45 native tests from the last recorded baseline.
- Whether the 6090 listener (repo service host) conflicts with any launch entry.
- The root cause of the `rust` partition image being missing.
- Meaning of the PDF ticket's `BUILD-HOLD` marker.

## 11. Next steps for the build agent

1. Run `repo --language=en tools setup all` and `repo --language=en graph --graph-policy=fresh` (or wait until capacity is free) to restore the graph. Not done here: those compile or write.
2. Check `repo --language=en capacity status` before any cargo or wasm run.
3. Use the restage and serve scripts above. Serve on 6080 is free.
