# Fleet status native readers D: fleet, broken, health, backlog

Readers live in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/` (`🌍️fleet`, `💥️broken`, `🏥️health`, `🌊️backlog`), each `pub fn read(&Context) -> Result<Json, String>` returning ordered facts in the TS emission order.

## What is native

- broken: boards read natively (existing validated reader, now exposing `read_board_text` and `RULES`), merged by `section` over order-preserving `Json` (counts `ok, broken, blocked, unchecked`; rows keep the key order of the board file, `origin` appended when absent). `lines` renders through the existing `broken::render`.
- health: records read with the dashboard fleet store primitives and the record schema, merged by `section` (port of `healthSectionV1`) over ordered `Json`. `lines` renders through compile-health `Board::render`; `Board::of` was added as the one visibility change in the owning crate.
- backlog: lag (`backlog::lag::collect`) and ticket activity (`backlog::collect`) streams run side by side; the policy logic that only existed in TS (`classifyPathV1`, `backlogReportV1`, `toolOutputFindingsV1`, the activity fold) is ported. Facts omitted when `over` and `toolOutput` are both empty.
- fleet: native precheck (`SEMIO_REMOTE_EXECUTION_ENDPOINT` or `selectedExecution` + `facts.execution` in `.cache/f/cache-facts.json`); without a published scheduler the source is `{}` without any child.

## Blocker (fleet)

The scheduler `/v1/fleet/load` and cache `/status` answer only to requests signed with the machine's fleet identity (role keys, server key check in `remoteCacheFetchV1` / `fleetSignedFetchV1`), and the key-sample blobs and sidecar tree code come from the same TS modules. No Rust port of that signing exists. As the one allowed fallback the reader starts one bounded helper child, `📥️readers/🌍️fleet/🟦️.ts` (run as `repo --repo <root> <helper>`), only when an endpoint is published; it prints `{fleet, fault}` as one JSON line and the Rust side applies the budget of the context, cancellation, an output cap and the bilingual cache fault texts (`error.cache-http|unavailable|malformed`). Consequence: the fleet source needs bun start-up plus two HTTP calls and does not fit the 400 ms summary budget; it shows as `error.budget` in the summary and is complete with `--detail`, `--section=fleet`, `--origin`. Removing this needs a Rust port of the fleet identity signer.

## Verification

- `🧪️tests/🧫️fixtures/group-d.json` is generated from the TS twin by `fleet-status-native-readers-d-oracle.ts` (`repo <file>` with `TZ=UTC`): broken section, health section, backlog facts and the watch-policy path classification. Rust unit tests in each reader compare the pretty JSON byte for byte.
- `fleet-status-native-readers-d-live.ts` runs the TS `runFleetCliV1` for live comparison with the native binary (`--json --section=<name>`).

## Remaining differences

- Path classification skips Unicode NFC normalisation (only the variation selector is removed); sort ties use code-point order where TS uses `localeCompare`.
- Backlog events behind are the floats the existing Rust lag reader computes.

## Status at hand-over

- `cargo test -p semio-framework-repo-cli --lib fleet::readers`: broken, health, backlog (classification and facts) and the fleet helper-answer tests pass against the TS-generated fixture.
- Not verified live: the repo runtime refused its registry handoff while this was written (other streams editing it), so the helper child (`repo --repo <root> <helper>`) and the native-versus-TS comparison with `fleet-status-native-readers-d-live.ts` could not be run end to end. The TS twin of the fleet section was observed live earlier (16 machines reporting), so the helper has a real endpoint to answer.
