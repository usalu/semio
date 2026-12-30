# ☎️ 172: a whole kernel call is announced, published, then cancellable

- Both routes (direct whole call, staged single call) report `RUNNING_PHASE` one turn before the call; the flow wasm driver publishes that phase at once. The direct call holds its output one turn, so a cancel discards it.
- Text: `running_announcement(operator)` (en, de), model crate.
- Laws: `a_direct_whole_call_is_announced_and_cancellable`, `a_staged_single_call_is_announced_and_cancellable` (brep `direct-route`), `a_running_announcement_is_published_at_once` (flow wasm).
- Nothing compiled or run; `apply-all.sh --check` passes. No third-party oracle.
- Open: no surface renders the text yet; geometry handles a discarded direct whole call created stay in the session.
