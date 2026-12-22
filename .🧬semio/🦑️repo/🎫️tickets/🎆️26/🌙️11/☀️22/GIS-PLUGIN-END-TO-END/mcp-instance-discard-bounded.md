# MCP instance discard is bounded

## Root cause
`PluginArtifactChannel::discard_instance` called `native_poll::close_poll`, which ran `semio_framework_async::block_on(poll.close(..))`. `GuestPollSession::close` loops `close_step` + `yield_once` until `Closed` or `Refused`, with no deadline. A guest whose close never settles after a budget-exceeded document load therefore spun at 100% CPU inside the MCP server's request thread for more than 14 minutes, freezing every other request. A `Pending` close also left the instance in `closing_instances`, so the next command was refused ("previous instance retains its original Source").

## Fix
- `budgets-and-limits`: new `INSTANCE_CLOSE_WALL_BUDGET` (5 s).
- `native-poll`: `close_poll` now drives `close_step` through `close_within(budget, step)`, which returns on `Closed`, `Refused` or the deadline. New `abandon_poll` leaks the unretired guest (its owned fields are `ManuallyDrop`; this is what `Drop for PluginArtifactChannel` already does) instead of unwinding the Store.
- `instances::discard_instance`: removes the instance first, and abandons it when the close did not complete. Session document, backbone binding and the closing marker are always cleared, so the next command opens a fresh instance immediately.
- Other `block_on` sites in the channel (`initial-document` `call_plugin`, `documents-and-backbone` archive decode) are not guest close/discard; `close_poll` was the only close path. All discard callers (`exchange-turns`, `document-load-report`, `channel-record`, `documents-and-backbone`, `projection-gis`) go through `discard_instance`.

## Test
`native-poll/🧪️tests/🦀️.rs` with language-agnostic corpus `close-budget.json`: stub close sequences (settles, immediate, never settles, delivered forever, refused) must return within the budget with the expected outcome.

## Why the abandoned guest is leaked, not dropped
The wasmtime `Store` lives inside `GuestInstance`, inside `NativeInstanceHome`, inside the Source-owned `OriginalNativeLease`, inside the `ManuallyDrop` fields of `GuestPollSession`. `Drop for GuestPollSession` and `Drop for NativeInstanceHome` assert `terminal_is_empty()` ("requires actual Source retirement" / "Source-funded physical closure") unless the thread is panicking, so dropping an unclosed session panics. A forced-retire path would be a new framework-level API in the poll session that retires the Source without a cooperative guest close; it does not exist and is out of scope for this fix. The leak is bounded by one instance per wedged close, logged, and ends with the process.

## Verification
Run with `repo cargo --store=shared --configuration=prototype --parallelism=2 -- test -p semio-os-mcp-workspace --lib native_poll::tests` (a first run without parallelism was sized at 6072 MB and could never be admitted).
