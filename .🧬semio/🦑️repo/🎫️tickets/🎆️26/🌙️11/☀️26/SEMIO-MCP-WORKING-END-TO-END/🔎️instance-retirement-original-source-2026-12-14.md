# Instance retirement: "previous instance retains its original Source" (2026-12-14)

## Chain
1. A guest turn fails its input admission (note: artifact_export, first action_prepare).
2. Channel reply (1): "guest failure: guest returned a compound or non-fault Source failure". Raised in
   `plugin-artifact-channel/🔁️native-poll/⚠️actor-failure.rs` `retry_lifecycle`: `primary_fault` only accepts a
   turn failure of exactly `{primary:{kind:"fault",original}, effects}`. Input-admission failures publish another
   shape (`Receiving`, `Value`, extra `receiptRefusal`/`contextRefusal`/`workRefusal` keys; see
   `🧵️job/⚠️failure/🫴️projection`), so the real refusal was hidden.
3. The channel then discards the instance; `close_poll` ended `Refused`: `Poll still owns its original actor failure
   reference` (`🔁️poll/🎛️session/🦀️.rs`, cleanup branch of `acknowledge`). The instance stayed in
   `closing_instances`, so every later open said "retains its original Source".

## Fixes
- Channel (`🧩️instances/🦀️.rs`): a closing instance retries its close before refusing; the refusal carries the guest's
  cleanup failure text (this is what exposed cause 3).
- Channel (`⚠️actor-failure.rs`): a non-fault failure now surfaces as a `guest.refused` fault carrying the decoded
  failure (its `Debug` rendering, max 4000 chars; serde_json is a dev-dependency only, so it is not used) instead of
  the generic text. Test extended in the same file (re-applied after the 17:48 reset to HEAD).
- Poll session (`🎛️session/🦀️.rs`): during cleanup, a retained actor failure reference no longer errors; it starts the
  failure service (`FailureStep::Bind`), which hands the reference back, after which close proceeds.
- Test `poll_tests::a_guest_turn_that_fails_its_input_leaves_a_retirable_source` (input-failure guest, refused turn,
  then close must reach Closed with an empty terminal state).

## Limits
The synthetic input-failure guest is refused earlier (missing core instruction), so the test covers
"refused turn then close" but not the exact retained-reference state; that fix rests on code reading and needs the
gateway flow to confirm. The note guest's underlying input-admission refusal is not yet known; the new message
will show it.

## Rebuild
Gateway only (`@semio-tech/framework-os-mcp-rs`). No note component rebuild.

## Verification status (final)
- Verified: poll-session lib 16/16 pass, including `a_guest_turn_that_fails_its_input_leaves_a_retirable_source`
  (run before the re-apply; the session fix was in place).
- Partly verified: `check -p semio-os-mcp` got past `semio-os-mcp-plugin-runtime` with no `error[E` lines before the
  coordinator stopped it; it never printed `rc=0`.
- Not verified: the channel unit test in `⚠️actor-failure.rs` was not run; the retained-reference cleanup fix is
  untested against a real guest (needs the flow run).
- Final files: `🗑️generated/flight67-backup/good/` (actor-failure.rs, instances.rs, poll-session.rs, poll-tests.rs).
- Watch in the flows: a retirement still stuck means the cleanup message now names its cause.
