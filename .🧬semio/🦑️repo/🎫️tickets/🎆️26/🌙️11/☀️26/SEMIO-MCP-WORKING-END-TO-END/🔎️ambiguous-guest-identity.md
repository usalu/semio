# Ambiguous guest identity in the MCP target directory

## Root cause
`ActionAdapter::target_instance` keyed `targets` by the JSON of the request target after filling `plugin_id`/`app_id` only for plugin-owned capabilities. A framework capability (`framework.createAlternative`) keeps `plugin_id: None`, so the same artifact got a second key and a second instance id (`0x8000_0000 + len`). `select_target` resolved both to the same guest, so `artifact_instance` found two instance ids for it and answered PRECONDITION_FAILED.

## Fix
`🌉️mcp/🔀️dispatch/🦀️.rs`: on a key miss the target is resolved first with a fresh probe id. If an entry with the same resolved identity (`artifact_ref`, `plugin_id`, `app_id`, `mode_id`, `window_id`, `instance_id`; see `same_guest`) exists, its instance id is reused. A key hit still re-selects with its known instance. The 4096 bound still counts request keys, and is checked before resolving.
The probe id stays bound inside the channel (`bound`/`selected` maps hold one small entry). It is never handed out and no guest is opened for it, because guests start only on exchange.

## Tests
- `🌉️mcp/🔀️dispatch/🔌️channel-port/🦀️.rs`: `MockArtifactChannel::register_artifact` and a `select_target` that resolves an artifact to its registered guest.
- Fixture `🌉️mcp/🔀️dispatch/🧪️tests/🧫️fixtures/guest-identity.json` (framework, plugin and framework again on one artifact give one instance; two artifacts stay apart).
- Rust test `actions_quick::request_targets_resolving_to_one_guest_share_one_session_instance` in `🌉️mcp/🔀️dispatch/🧪️tests/🔬️quick/🦀️.rs`.

## Independent Oracle

`🌉️mcp/🔀️dispatch/🧪️tests/🐍️guest-identity-oracle.py` derives the distinct instance count and the answered instances of `🧫️fixtures/guest-identity.json` with SQLite (a join of requests onto registered guests, grouped by guest identity). Result: 2 rows, 0 failed.
