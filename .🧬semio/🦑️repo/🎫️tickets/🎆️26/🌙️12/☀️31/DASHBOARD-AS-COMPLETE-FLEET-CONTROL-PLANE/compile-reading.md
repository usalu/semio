
contracts read to the end 15:30

Stage `agent-runtime-neutral-contracts-stage`. Read by hand, not compiled. No compile error found. Mended, warnings only (paths below the module folder):

- `🧪️tests/🔬️unit/🦀️.rs`: `Read`/`Write` imported only on unix; redundant `document.clone()` in the status arm; `std::collections::BTreeMap` qualification; `allow(clippy::unnecessary_wraps)` on `mute_host`, `sloppy_host`.
- `🔌️adapters/🥧️pi/🧪️tests/🔬️unit/🦀️.rs`: imports used only by the unix module `real` moved into it (unused on Windows).
- `🔌️adapters/🧪️fake/🦀️.rs`: unused carrier parameters are `_`; `allow(needless_pass_by_value)` on `agent`.
- `🔌️adapters/🐑️herdr/🦀️.rs`: same allow on `Actor::emit`, `Actor::call`, `impl Refusal`.
- `🔌️adapters/🥧️pi/🦀️.rs`: same allow on `Shared::emit`.

Not proven: that `OwnedJsonSchemaValidator` is `Send + Sync` (needed by the static `Contract`; other statics in the repo suggest yes); what the tests assert at run time against schemas and tapes; clippy's exact verdicts.

window stage read to the end 15:38

Stage `fleet-window-reads-the-records-stage`. Read by hand, not compiled. Paths below the dashboard module.

Errors mended:
- `🌀️daemon/📊️fleet/🦀️.rs`: `.map(client_source)` still used after the function was removed; now `Store::of`.
- `🩻️fleet-facts/🧪️tests/🔬️unit/🦀️.rs`: `validate_value` takes the pack JSON value, not `serde_json::Value`; now `validate_json`.
- `🌀️daemon/🩻️fleet-facts/🧪️tests/🔬️unit/🦀️.rs`: helpers used `Stream::pair` and `last_shared_control_frame`, which do not exist on Windows; helpers and their two tests are in `#[cfg(unix)] mod views`.

Warnings mended: `allow(needless_pass_by_value)` on `Warnings::say` and `Frame::line`; `joined` takes a slice; `std::sync::Arc` qualification in the terminal fleet test.

Will fail at run time: `every_view_of_the_fixture_fleet_is_pinned_in_both_languages_narrow_and_wide` has no golden files yet in `👁️fleet-view/🛰️machines/🧪️tests/🧫️fixtures/` (only `🔣️.json`).
