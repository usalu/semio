# Capacity gate: a request above the host ceiling waited for ever (2026-12-14)

## Symptom
`repo cargo ... test ... retained_progress_steps_cost_a_bounded_number_of_original_turns` waited 78+ minutes (run 20261214T002842810Z-16041-io8rhe): "need 7267 MB ... exceeds the 5612 MB this host can provide now ... lower --memory to at most 5612 MB". `repo cargo` has no `--memory`.

## Root cause
1. The learned estimate (7267 MB) exceeded the memory the host can ever give tracked work (`reachableMegabytes`, the drain: available plus everything of ours, minus the floor). Its reduced start (`floorMegabytes`, 2112 MB) did fit, so the request was not "unreachable" and was never refused.
2. In the queue decision the barrier ("drains") only forms for a request whose need is at most the drain. A request above the drain therefore held no place in the line: newer small requests kept taking the memory it waited for, so it never saw the whole drain free (permanent starvation).
3. The wait line advised `--memory`, which `repo cargo` does not accept.

## Fix
- Queue decision (Rust `📏️decision/🎫️queue/🦀️.rs` and TypeScript `📏️decision/🟦️.ts`, kept in parity): for an ordinary fresh request (not rebuild, replaced, elastic, quiet, growth, upgrade, lent) the need of its minimum jobs is clamped to `max(drain, least)`. A request whose least need exceeds the drain is unchanged (still refused as unreachable). The clamped request now `drains`, so it holds the line against newer requests, is admitted alone once the memory is free and is labelled `shrunk` so its compiler broker grows the grant unit by unit; the warden still suspends or cancels it.
- Texts (`🧬️schema/🔣️.json`, en + de, `waitingUnreachable`): no `--memory` advice; the line says the request runs alone with at most N MB once every run of ours ended and grows afterwards, and that closing other programs gives it more. Wait-line fixture `🧪️tests/🧾️blockers/🧫️fixtures/wait-lines.json` updated.

## Tests
- Fixture `🧪️tests/🚫️unfittable-request/🧫️fixtures/🔣️.json` (`holdCases`), Python oracle `🐍️.py --hold`, TypeScript test `🟦️.ts`, Rust test `🎫️gate/🚪️selection/🧪️tests/unfittable.rs` (`a_cargo_build_above_the_ceiling_of_the_host_holds_the_line_for_the_ceiling_instead_of_starving`).
- Existing suites rerun with `repo test-file`; see the final message of the session for results.
