# 🔀 Merge report: area rust-and-rest

Done (28 December). Everything is in STAGE (`/Users/ueli/t/merge`); nothing was written to LIVE, BASE26 or S26. Nothing was compiled. Scripts: `/Users/ueli/t/merge-work/rust-and-rest` (`r.py` holds the framework resolutions). Lost lines per owner: `merge-rust-and-rest-lost-dec27.md`.

## Counts
- 946 plan paths in the area with an mtime before the cut: 335 conflict, 214 merged, 384 kept-only, 13 other.
- Conflicts: 150 framework, repo, hub, dev and root files resolved; 25 plugin files (4 merged cleanly, 3 jack files by hand, 4 LIVE because another worker rewrote them, 14 left LIVE); the rest are Cargo.lock files, where LIVE stays.
- Changed in LIVE after the plan: 18 re-merged cleanly, 2 handled by hand (testing laws, mounted-instance components).
- Checked: 768 text files of the area are marker-free; rust parses (rustfmt), JSON and TOML parse, TypeScript passes `bun build --no-bundle`. The one rustfmt complaint (`🌉️mcp/🧬️schema/📋️reports`, identifier `gen`) comes from checking with edition 2024. No tests were run.

## New paths in STAGE that the plan does not list (please land them)
- `🔌️plugin/🎞️media/🖼️artifact/🦀️.rs`: LIVE plus `structured_media_artifact`.
- `🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🎞️media/🧪️tests/🫴️encoder-lending/🦀️.rs`: imports from `semio_plugin_media_export`.

## Judgement calls for the coordinator
1. Media: our crate `semio-plugin-media-export` wins over LIVE's `semio-plugin-media-artifact` (created on LIVE after the rollback). LIVE's `🎞️media/🧾️artifact/` becomes orphaned; I deleted nothing.
2. LIVE's newer design stays for: history undo order across members, spr paged records, SVG export (our precise projection functions are lost), fleet cache refusal, activation registry, repo cargo scheduler and early planning, archive record limit, job refusal reporting. `failure_refusal` replaces our `cause_error`.
3. Kept from LIVE although our copy never had it: world `source_layers`, `quote_refusal`, `held_view_lanes`.
4. Input field ordinals: completion 15, max_length 16, max_bytes 17, focus_revision 18. The TypeScript wire side (area ui-os-ts) must agree.
5. `createBundledPluginSource(registry, announced, version?, { probeDescriptor })`: LIVE's ShellHost compiles unchanged, but should pass `version` (area ui-os-ts). Our `createturnoutcomebroadcast` tests that pass `version` second must pass `registry` first.
6. Trinity graph dev install: `full-roster` / `graph-roster` features kept, graph-member dependency not optional.
7. Every Cargo.lock: LIVE stays; cargo rewrites it.
8. Do not land the `gone-live` entries (for example cad `📂️folder.rs`): LIVE removed them.

## Open points
- Trinity rewriting (8 conflicted files) keeps LIVE's redesign (expression language) while its cleanly merged and kept-only files carry our Jack-DSL design. It will probably not compile; its owner must choose one. Forms try/results/viewer windows keep LIVE's newer version.
- Duplicate or missing definitions can only show at compile time. Most likely places: media imports, `source_layers`, the MCP approval gate (`pass_approval_gate` got a `destructive` argument), mounted-instance initial field numbers.
- `next_child_group` and its test remain without a caller.
- The one `binary` plan entry was not looked at.
- Others were still editing LIVE at 01:50 on 28 December (testing laws, instance components, writer manifests): re-check `mtime` before landing each file.
