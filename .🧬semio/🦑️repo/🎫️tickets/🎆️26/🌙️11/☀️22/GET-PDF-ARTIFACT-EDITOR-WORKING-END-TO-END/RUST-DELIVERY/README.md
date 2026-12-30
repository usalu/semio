# Rust: a remote document message is never lost silently (2026-12-23)

Patch `rust-delivery.patch` (43 files, one of them TypeScript). **Nothing was compiled, run or formatted.**

`patch -p1 -F0` applies it on a copy after `host-fault-effect`, `small-fuel`, `import-safety`, `view-only-pdf`, `remote-delivery`, `receipt-race`, `import-lane`, and `interface-batch` still applies after it. No file is shared with that stack. No `Cargo.toml`, version or crate change, no new dependency.

## Delivery
- **One queue per subscriber** (`🔄️sync/📬️event-delivery`, new) replaces `broadcast::channel(256)` in the native and wasm actors.
- **Order:** all events share the queue in send order. Status, presence, progress and preview are thinned above 256 (the newest status, presence and progress stay), never reordered.
- Events sent before the first subscribe are kept for it.
- **Behind:** the queue is emptied, holds one `Conflict` `document-backbone.backlog-capacity`, then closes.
- **Bounds:** 16 MiB of content per subscriber, 64 MiB per `ArtifactHost` (the largest holder ends). The largest queued archive of a subscriber is not counted (up to 128 MiB, so a large document can open).

## wgpu shell: a refused content event
`artifact_delivery` (pure) decides by the structured fault code:

| Guest answer | What happens |
| --- | --- |
| accepted | next event |
| `document.loading` (import or load running) | this event and all after it go back to the front of the queue, counted again; retried every 500 ms; no notice. A long import ends in the backlog conflict |

Before decoding an archive the shell sends the guest an empty change batch: while a file import runs it is refused, so a waiting archive (up to 128 MiB) is not decoded on each retry. A refusal the empty batch does not meet (a whole-document load) still decodes once per retry; only the raw bytes are kept in between.

| anything else, or no plugin, or an undecodable archive | notice, document detached, nothing later is applied |

- Only frames drive the pump, so the chrome deadline (`sync_retry_at_ms`) asks for one while events wait. A finished pump wakes the loop, and the next frame build publishes the deadline. Read from the code, not run.
- While waiting, status and presence behind the held event wait too.
- **After a refusal for good**, the document shows everything up to that event, possibly plus the first changes of the refused batch (the guest may apply part of a batch before refusing). Local edits are no longer shared. Opening the document again reloads it from its folder or hub log.
- Native `apply_mutations` and archive loads dropped the guest's fault code; they now keep it. In the browser build, `applyMutations` of the wgpu plugin handle now attaches `fault` to its error.

## MCP gateway
- The pump takes content only while `HubJournal` holds at most 16 MiB (it can exceed that by the one delivery that crosses it, which is what makes the next command fold it). The rest waits in the queue, where the queue's bounds apply. A fold or new baseline wakes the pump.
- **Order stays strict:** no status, session or presence overtakes waiting content. Only a conflict that ends the link (`access-revoked`, `link-expired`, the backlog) passes at once.
- While `await_live` or `await_acknowledged` waits, the journal takes everything, so the awaited status arrives with all content before it, within the existing wait limit. The next command folds. The waiter lifts the bound instead of folding itself because `artifact_open` waits before any guest exists that could fold. The journal can therefore exceed 16 MiB by what arrives during a wait (at most 10 s).
- `await_live` still answers at once from an older `Live`; everything sent before that status is already in.
- Behind: the link is terminal, edits are refused with the code and the English and German text, `artifact_open` opens a fresh link. So a session that only reads and never commands ends this way after about 32 MiB.

## What the user sees
- "This window fell too far behind and stopped receiving changes to this document. Changes you make here are no longer shared. Close the document and open it again." (German: as in the TypeScript patch.) The sync card shows "conflict"; the notice closes after 4 s.
- Refused for good: the guest fault's own notice. Undecodable archive: "Document restore failed" / "Dokumentwiederherstellung fehlgeschlagen".

## Crate size (measured on copies, before → after)
| Crate | Lines of 4000 | Bytes of 262144 | Files of 32 |
| --- | --- | --- | --- |
| `store-sync` | 2130 → 2532 | 121815 → 138464 | 10 → 11 |
| `store-sync-native` | 3699 → 3695 | 204691 → 204799 | 14 |
| `renderer-wgpu-shell-pointer` | 3935 → **3943** | 247419 → **247806** | 22 |
| `renderer-wgpu-shell-sync` | 802 → 848 | 45527 → 48381 | 10 |
| `renderer-wgpu-program-bridge` | 2355 → 2355 | 185341 → 185651 | 15 |
| `os-mcp-routing` | 1458 → 1511 | 88927 → 91059 | 3 |
| `os-mcp-workspace`, `shell-vocab` | +1, +4 | +82, +626 | |

`shell-chrome-state` could not be measured on copies; it was 2154 lines and gains about 3.

## Tests
Fixture `🏪️store/🧪️tests/🧫️fixtures/document-event-delivery-v1/🔣️.json`: queue cases (with `tokio`'s unbounded channel as independent oracle), guest cases (refused while loading then delivered in order; until the bound is passed; refused for good; without a code), journal at its bound then folded, a tail larger than the journal bound followed by `Live`, an acknowledgement with a full journal (`semio-os-mcp`).

## Commands to run later (root `Cargo.toml`; `$T` is the ticket folder)
```sh
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" delivery-sync test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-os-store-sync -p semio-os-store-sync-native -p semio-os-store-sync-tests-1
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" delivery-sync-2 test --no-fail-fast --manifest-path Cargo.toml -p semio-os-store-sync-tests-2
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" delivery-mcp test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-os-mcp -p semio-os-mcp-workspace
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" delivery-shell check --all-targets --manifest-path Cargo.toml -p semio-renderer-wgpu-shell-pointer -p semio-renderer-wgpu-shell-sync -p semio-renderer-wgpu-shell-chrome-state -p semio-renderer-wgpu-native-probe
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" delivery-wasm check --manifest-path Cargo.toml --target wasm32-unknown-unknown -p semio-os-store-sync-wasm -p semio-renderer-wgpu-program-bridge
```

## Still open
- Compile errors and warnings are possible anywhere; packages in the commands are unchecked; `rustfmt` is not installed here.
- No test drives the wgpu pump, its retry wake, or the MCP gateway end to end; the guest cases run the same decision and requeue in a test loop, not the shell's loop.
- New events that arrive while the wgpu shell is idle are still only taken at the next frame (as before).
- Events kept from before the first subscribe could change what an existing actor test sees first.
- An open document with no subscriber fills up to the bound, then holds only the conflict.
- `shell-pointer` has 57 lines left.
- The React shell's archive read-back gap during an import is handled outside this patch.
