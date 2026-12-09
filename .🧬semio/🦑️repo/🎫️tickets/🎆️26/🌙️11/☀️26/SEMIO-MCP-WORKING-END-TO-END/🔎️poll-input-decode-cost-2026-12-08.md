# 🔎️ Poll input decode cost: root cause of the `Pending 0/1` document-load stall (2026-12-08)

## Symptom

`artifact_export` / `action_prepare` of a fresh `s.note.note` ends `BUDGET_EXCEEDED (22 polls in 215 s, last status Pending 0/1)`: every archive-load poll costs about 10 s, so the 215 s budget buys about 22 polls and the load needs more.

## Measurement (stage profile, `SEMIO_LOAD_TRACE=1`, probe `stall-5`)

New host counters (`GuestPollSession::take_stage_profile`, printed as `[load-trace] stage-profile ...` next to `poll-turn`): steps and guest execution fuel per `drive_inner` stage, per acknowledgment kind and per `Phase`.

- All guest fuel is in stage 4 (`advance_native`); stages 0, 10, 29 etc. cost 0 fuel. Host protocol steps are therefore not the cost, the guest instructions are.
- Per turn (guest instructions, steady state): Wake turn about 97 M (`input-progress` acknowledgments about 3 260), command-page turn 306 M to 397 M (about 7 500 input-progress), lifecycle and open turns 11 M.
- The guest sampler (`SEMIO_GUEST_PROFILE`), outermost frame by export: `semio_owned_admit_actor_input_v1` (function 85822) 79.8 % of 14.8 G sampled instructions, `semio_owned_poll_v1` (85837) 19.8 %.

## Root cause

The guest admits each Poll by decoding the host's JSON wire through the generic native receiver (`OriginalJsonOutputSource<ActorInput>`). That receiver is a paid, auditable state machine: every JSON token goes through slot capture, bind, reserve, seed, advance, take and push actions, about 2.4 M guest instructions per token. The canonical empty Poll, lifecycle ack and ordinary open already bypass it with hand-written inline decoders (`🧰️framework/.../📥️input/📡️wire`), but the two shapes the document load repeats thousands of times did not:

- `{"Poll":{"events":["wake"],...,"limits":[11 scalars]}}`: about 40 tokens, 97 M instructions.
- `{"Poll":{"events":[],"command_page":[{cursor of 11 fields},[page bytes]],...}}`: one JSON number per page byte, 306 M to 397 M instructions per delivered page.

One archive-load poll is one page turn plus several Wake turns: about 650 M instructions, about 10 s interpreted.

## Fix

Two more canonical inline decoders in `semio-plugin-actor-input-wire`, selected exactly like `empty_poll` (same grant, depth, item and byte gates; decline leaves the generic decoder to decide):

- `🌀️wake-poll.rs`: one Wake event.
- `📄️command-page-poll.rs`: one cursor plus one page of up to 4096 bytes, built with `FixedCommandPage::try_copy_from`.

Both spend exactly `wire.len() + 2` work units and post exactly the retained capacity their typed input retires (`EVENT_BYTES`, resp. 4096). `poll_wire::uint_of` factors the decimal reader.

## Tests (language-agnostic fixtures plus independent oracles)

- Fixtures `🧫️wake-poll.json` (12 rows), `🧫️command-page-poll.json` (19 rows) in the input `🧪️tests`, scenarios in `🥒️wake-and-command-page-poll/🥒️.feature`.
- Oracle 1: `serde_json` decoding of `ActorInput` (Rust tests, `repo cargo ... test`: 14 passed).
- Oracle 2: `🐍️poll-wire-oracle.py` (Python `json` + regular expressions, no shared code): 31 rows PASS.
- Law: the inline decode spends `wire.len() + 2` work units, retire releases the whole page, declines leave no partial input, short grants decline before allocating.

## Files changed

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/📡️wire/`: `🌀️wake-poll.rs` (new), `📄️command-page-poll.rs` (new), `🌀️poll-wire.rs` (`uint_of`), `🦀️.rs` (modules).
- `.../📥️input/🦀️.rs`: fields `wake_poll_bytes`, `command_page_poll_bytes`, their `select`, and the two inline attempts in `advance_json` before the generic decoder.
- `.../📥️input/🧪️tests/`: `🧫️wake-poll.json`, `🧫️command-page-poll.json`, `🥒️wake-and-command-page-poll/🥒️.feature`.
- Host instrumentation (opt-in `SEMIO_LOAD_TRACE`): `.../🖥️host/🔁️poll/🎛️session/🦀️.rs` (`StageProfile`, `take_stage_profile`, `json_shape`), `.../🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔁️native-poll/🦀️.rs` (prints `stage-profile` and `poll-input`).
- Ticket: `🐍️poll-wire-oracle.py`, this report.

## Verification status

- Unit and fixture tests: `repo cargo --store=shared --configuration=prototype -- test --manifest-path <wire crate> --lib`: 14 passed (includes serde oracle, heap audit, exact work, retire balance). `python3 🐍️poll-wire-oracle.py`: PASS.
- End to end (`probe-flow.py 🧪️flow-note-export-stall.jsonl`) is NOT yet confirmed: the guest component embeds the wire crate, so `repo run semio-hub-note-component:component:prototype` must finish first. Run 1 failed on a peer's concurrent Nx plugin change ("Original private Nx dependency implementation differs"); run 2 (`🗑️generated/note-build-2.txt`) was still reading the project graph behind other agents' 5 to 6 GB jobs. Expected effect: Wake turn about 97 M to about 1 M instructions, page turn 306 M to about 1 M, so one archive-load poll drops from about 650 M to about 70 M instructions (the remaining cost is the poll export itself, 20 % of the profile).
- Next check after the component is published: `SEMIO_LOAD_TRACE=1 PROBE_STDERR=... python3 🐍️probe-flow.py 🧪️flow-note-export-stall.jsonl 900` and compare the `stage-profile` fuel per turn (Wake / page turns should be about 10 M or less in total).
