# Lane RPA result (wave 12/11)

Drift: grant-shaped `step(grant)`/`close_step(grant)` became effect-shaped `step(body, effect)`/`close_step(body, effect)` returning `OriginalRetirementPoll`; also `close_factory_ticket(slot, body, effect)`, `SharedUtf8::admit(.., &mut Option<usize>)`, `run_frame_owner_turn` advance returning `(step, bool)`, io `serialize/deserialize(.., control)`, `RetainedTextEnvelope::step(.., effect)`. Clean target: tests fund through `EffectBank`/`bank_run`; new shared helpers `stocked_bank`, `controlled_step`, `bank_primitive` in `framework/.../value/testing/admission`.

## Crate status
| crate | status |
|---|---|
| semio-os-kernel-neural-engine (tests) | fixed, `check --tests` exit 0 (verified) |
| semio-os-semio | edited (RetainedTextEnvelope effect arg, Octets arm); last check ran before the fix landed; re-verify |
| semio-os-store-read | rewritten tests (reply-shaped); not re-verified after rewrite (earlier run showed no new error lines for it, but not a proven green) |
| semio-os-store-sync-native | fixed arity + FolderEvent Debug (`.err().expect`); in the 2nd run no error reported for it; not individually confirmed |
| semio-os-store-backbone, wgpu-frame-job, flow-snapshot-laws, tests-05-3, tests-19, 3 `is_ready` plugin crates | already migrated by peers / edited; no error in my runs; tests-05-3, tests-19, wgpu-frame-job depend on docs-envelope/routers/paint libs that are red, so blocked, not proven |
| flow retirement-tests, generation3d geometry-inputs / io-binary / transforms | edited; BLOCKED by foreign lib error `semio-plugin-instance-docs-envelope` (`from_verified_pack` missing on `RetainedPersistedDocumentHydration`, maintenance-ladder:307) |
| semio-s-artifact-mathematical-equation | edited (IoRunControl); check was queued behind capacity, not run |

## Foreign lib errors blocking (not mine)
semio-ui-wgpu-paint (`idle_presentation` on UiInputNode), semio-framework-surface-paint (Vec<(String,RasterSourceLease)> collect), semio-plugin-instance-docs-envelope (`from_verified_pack`; vcs genesis has it, store hydration lacks it), semio-plugin-host-routers (`GuestFault` variant).

Not done: verification of items marked unverified/blocked. Nothing closed, no ticket ops.
