ready to land: /Users/ueli/semio-wave-sp/1208/FB3/a (FB3a, proven) and /Users/ueli/semio-wave-sp/1208/FB3/b (FB3b after FB3a, Rust glue in repo-cli compile-unproven); queue lines 1-2, precheck OK

# FB3: native repo never bricks on contract drift (12/08 03:55)

## Dedupe: what was already live
- (a) `Namespace::Drifted` is in live (`🚀️launcher/📦️workspaces/🦀️.rs`, `script-runtime` treats it like Detached, `entrypoint` refusal names `🚀️launcher/📥️install/🐚️.sh` / `🔵️.ps1`, fixture `drifted.json`, vector row `drifted-contract`). Proof now: `cargo test -p semio-framework-repo-launcher-workspaces` (pinned nightly, private target, proof slot): 13 passed incl. `drift_classification_requires_the_owned_attached_endpoint`. The installed `~/.local/bin/repo` (12/06 12:28) predates the entrypoint edit of 12/07 15:01, so the binary needs one reinstall to carry it (operator: `bash 🚀️launcher/📥️install/🐚️.sh`). No stage needed.
- (b) already live from a peer: `x-contract` in the capacity and disk-watermark schemas, `schema_contract`/`without_annotations`, `contract_holds`, `📜️contract` (`schema_holds`, `conforms`). Descriptions/titles/comments no longer count.
- Not covered by live: an explicit contractVersion, and refusals that name the differing part (the text only said "reinstall").

## FB3a (capacity-schema crate, proven)
- `Protocol.const.contractVersion` (1), compared first; `difference(compiled, document)` returns the JSON pointer of the first differing part (version, then `/x-contract`, then declared parts in order, down to the leaf or the missing subtree); re-exported as `schema_difference` through `sampling` and `gate/status`.
- Vectors `🔏️contract-vectors.json` gained `part` per case (+4 version cases); Rust tests check them; independent oracle `🧪️tests/🐍️.py` (different algorithm: leaf flattening, shortest unshared prefix) agrees 20/20.
- Red: staged tests against the live lib: `E0425 cannot find function difference` (4 errors). Green: `cargo test` of the crate in a standalone workspace with live Cargo.lock: 4 passed.

## FB3b (repo-cli glue, after FB3a; NOT compiled)
- `📜️contract`: `inspect(root) -> Result<policy, "<file>#<pointer>">`, `of` = `inspect().ok()`; policy shape mismatch names the key (`mismatch`, vectors in `contract.json` gained `part`).
- `🏃️run`: refusal keeps reason + part; `refusals.json` `contractChanged` (en/de) now says "Differing part: {part}" and names the seed installer (bash / PowerShell) instead of `repo run repo-mcp:install`, which cannot work without a working native.
- (c) `🦀️cargo/🦀️.rs`: when the checkout's cargo launcher contract differs from the compiled one (byte compare in `build_request::read`) native no longer prints "ingress unavailable" and exits 2; it returns None, so the entrypoint hands the request to the sealed build implementation, which reads the live contract and runs the pinned toolchain. Every other ingress already fell through that way.
- Not proven: repo-cli needs a multi-GB build; host had 17 GiB free and load 50-70, so no compile. Desk-checked types only; the train gate is the first compile. If it refuses, the fix is in those four files.

## Follow-ups
1. `build_request::read` still compares schema bytes (limit = compiled length, so any longer wording edit declines the native ingress); give those schemas an `x-contract` and compare via `schema_contract`. Needs an Ajv-strict check (cargo launcher schema is added to Ajv strict in `🧪️tests/🟦️.ts:27`).
2. Reinstall the native binary on machines once FB3b lands.
