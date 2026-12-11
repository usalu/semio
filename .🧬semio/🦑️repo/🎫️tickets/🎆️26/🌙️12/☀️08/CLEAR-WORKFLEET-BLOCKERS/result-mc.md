# result-mc (lane MC, wave 1210): MCP front that survives backend restarts

## Finding
- Both servers are started by the clients (`.mcp.json`, `.codex/config.toml`) as `repo mcp` and `repo dev mcp stdio os ...`. `~/.local/bin/repo` is the stable dispatcher; it does `dispatch_installed()` and hands the process over (`handoff`) to the generation binary `~/.local/share/semio/repo/g/<id>/repo`. The generation IS the MCP server, so it dies or goes stale whenever a generation is installed, and nothing reconnects the client session. `dev mcp stdio os` additionally boots through the bun workspace route (slow).

## Done (see Update 06:25 for verification)
New std-only crate `semio-framework-repo-mcp-front` at `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🛡️front/` (README.md there states the contract):
1. Instant start: front answers `initialize`, `ping`, `semio/front/health` itself and `tools/list` from a snapshot (`<installation>/front/<name>.json`, refreshed from each healthy backend; `notifications/tools/list_changed` when live differs).
2. Lazy binding: backend spawns in the background; the client's initialize params are replayed into every new backend (initialize + initialized). Server-to-client traffic (roots/list) is forwarded verbatim.
3. Reconnect: backend exit -> respawn with backoff 0.25-5 s forever; in-flight reads replayed, in-flight calls get typed `backend-lost`; a change of `current.json` / `dispatch-native.json` replaces an idle backend (busy ones finish first); the generation path is re-resolved on every life.
4. Bounded wait: requests during restart queue up to `SEMIO_MCP_FRONT_WAIT_SECONDS` (120) with `notifications/progress` every 2 s (en+de text) when a progressToken exists; then typed `backend-wait-expired` / `backend-unavailable` (data.kind, retryable, en, de, remedy en/de, detail = backend's last stderr line). `repo mcp --front-health` probes (JSON on stdout, en+de on stderr, exit 0/3).
5. Hook: `⌨️cli/🚪️entrypoint/🦀️.rs` `front()` runs before `handoff` in the installed-dispatcher branch, only for `mcp` / `dev mcp stdio os` (help/dry-run pass through; the backend child sets `SEMIO_MCP_FRONT=1`, so no recursion). MCP client configs are unchanged: no per-machine step, the next dispatcher refresh activates it. The front lives in the dispatcher (changes only on install), not in the generation.
6. Tests (written): `🧪️tests/🔁️session-across-restart` (fake client across slow boot, crash mid-call, generation change with busy/idle backend, unstartable backend then repair, snapshot + list_changed, EOF after delivered request, probe) against `🎭️fake-backend`; `🔬️scan-against-serde-json` (scanner vs serde_json on `🧫️fixtures/🔬️scan-vectors.json`); `🥒️.feature` for the session test.

## Edits already applied before the 05:00 freeze reached me (please decide)
- New dir `🔌️mcp/🛡️front/` (inert until something depends on it).
- Wiring: `⌨️cli/📦️packages/🦀️rust/Cargo.toml` (+1 dependency), `⌨️cli/🚪️entrypoint/🦀️.rs` (+`front()` and 1 call), `⌨️cli/README.md` (1 sentence), root `Cargo.toml` + `🧰️framework/Cargo.toml` (+1 workspace member each), `📋️build-owners.json` (+1 owner), `Cargo.lock` refreshed by `repo cargo`.
- Risk: the crate has never been compiled, and the cli now depends on it, so an install that includes it can fail. To keep it out of the install: remove the `semio-framework-repo-mcp-front` line from the cli Cargo.toml and the `front(&original)` call + `fn front` from the entrypoint (the crate and member entries can stay). I did NOT revert, to honour the freeze.

## Not done
- No compile, no test run: `repo cargo` refused ("installed repo does not match the checkout's contract", reinstall failing/running); retried ~10 min, then stopped on the freeze. First action after INSTALL LANDED: `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-mcp-front`, then fix compile errors (lints are warn-only), then `check -p semio-framework-repo-cli`.
- Not verified in the field (needs a dispatcher refresh by install). The first-ever run has no snapshot, so the first tools/list waits for the backend (bounded).
- Risk to review: the front never kills the backend's process group, only the child.

## Update 06:25 (after INSTALL LANDED 80beca077db0)
- `repo cargo ... -- test -p semio-framework-repo-mcp-front`: exit 0, 10/10 tests pass (7 session-across-restart incl. crash, generation change, refusal+recovery, snapshot, EOF, probe; 3 scanner-vs-serde_json). Two fixes were needed: a peer's regeneration had dropped the crate from the root `Cargo.toml` members (re-added; `🧰️framework/Cargo.toml` and `build-owners.json` kept it), and `scan::array_len` had been lost from the scanner file (re-appended).
- `check -p semio-framework-repo-cli`: fails in a PEER's code, not the front: E0425 `machine_state::identity` at `📚️library/🏗️build/🏡️resident/🚪️client/🩺️status/🪪️identity/🦀️.rs:57` (lib stage, so the bin with my `front()` was not reached by this check). Not touched by me.
- The front IS in the installed generation: `front-health` and the probe client string are present in `80beca...` and in `~/.local/bin/repo`; so no INSTALL REQUEST is needed for it.
- Live, with the installed binary: `repo mcp --front-health` -> `{"ready":true,"elapsedMs":94,"tools":64}` (exit 0, en+de line). A piped session (initialize, initialized, tools/list, semio/front/health) got the initialize answer at once, the health row `state:starting queued:1`, then the 64-tool list once the backend was ready, and wrote `~/.local/share/semio/repo/front/repo-claude.json`.
- Known nit (needs a later install, not urgent): the cold-start synthesized `serverInfo.name` is the cache name (`repo-claude`) instead of the backend's `repo`; later runs use the snapshot of the real initialize result. Not yet exercised live: crash/generation-change on the real backend (covered by the fake-backend tests), the `dev mcp stdio os` route.
- Existing clients keep working unchanged; running MCP sessions that were started before the install still talk to the old generation process and need one reconnect (/mcp) to get the front.

## Update 07:00: first-run serverInfo.name
- `Config.server` (new) is the `serverInfo.name` of the synthesized first-run handshake: `repo` for `mcp`, `semio` for `dev mcp stdio os`; the cache name (`repo-claude`) is only the snapshot key. Test `the_first_run_handshake_names_the_server_not_the_cache`; crate now 11/11 green (8 session + 3 scanner). Files: `🔌️mcp/🛡️front/🧭️supervisor/🦀️.rs`, `🚪️launch/🦀️.rs`, `🧪️tests/🔁️session-across-restart/🦀️.rs`. Needs the next install to take effect.

## Update 07:55: root Cargo.toml member dropping
- The crate is already declared at the source of the generator: membership is derived from the manifests on disk (`membersPlan` over the `member-manifests` glob `🧰️framework/**/📦️packages/🦀️rust/Cargo.toml`, `📚️library/🗂️workspaces/🦀️cargo/🟦️.ts` `membershipTarget`); there is no taxonomy/registry entry per crate to add (the sibling `🪢️wire` has none either). `repo verify cargo-members` ran to "every Cargo workspace lists exactly the crates its declared roots contain" with the crate listed in root `Cargo.toml` (line 875), `🧰️framework/Cargo.toml` and `📋️build-owners.json`.
- So the 07:33:09 loss was not a regeneration that excludes the crate; it matches SW's stale-put quarantine (07:45: a stale m10/m16 put of an older Cargo.toml, rewritten back locally) or a peer's writer from a tree snapshot made before 04:5x. If it recurs, `repo verify cargo-members` (check) tells in one run whether disk and manifest agree; the generator's write mode would re-add it.
- `repo cargo -- test -p semio-framework-repo-mcp-front` after this: exit 0, 11/11.
