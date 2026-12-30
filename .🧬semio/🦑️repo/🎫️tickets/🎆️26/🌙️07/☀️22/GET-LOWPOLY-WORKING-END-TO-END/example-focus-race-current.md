# Example focus race in host mode

The example picker captures `focusedApp` and its controller in `dispatchActiveExample`, then awaits `openExampleAfterActivation` before handing `setActiveExample` to the input funnel. The funnel resolves the target against the live active window. `resolveDispatchTarget` treats only scoped commands and `setActiveTool` as app-wide: an unscoped `setActiveExample` follows the active spawned window even when that window belongs to a different controller.

Ticket-local `example-focus-race.test.ts` invokes the real `buildActiveExampleAction` and `resolveDispatchTarget` with a Lowpoly selection and a subsequently focused different spawned app. The light Vitest run `20261227T150236994Z-23942-6ypmd1` failed: the resolver returned `other` instead of Lowpoly. This is a direct resolver reproduction, not a current-build browser journey; no production files were changed.

An app-wide controller check prevents dispatch to a different app, but it is not sufficient by itself to distinguish two live instances of the same app. The picker needs to preserve an exact originating instance/window authority across activation and document-switch handling, including the case where that owner retires. Verify duplicate picks and cancellation using the existing activation and input-funnel tests rather than addressing only the controller.

## Fix and verification

The picker captures plugin, app, instance and spawned identity at selection and dispatches through the current stable input funnel after activation. The host resolves that identity against the live session and panel, preserves the target workspace mode, and refuses an absent, replaced or reused owner instead of falling back to another app or instance. The captured label remains attached to the choice. The browser replacement route checks its current document against the expected program before rebinding it; opening-gate matching now includes both plugin and instance. The guest invocation carries only its ordinary arguments.

Neutral cases exercise focus changing to another app and another instance, a closed owner, a reused spawned id, and primary-session replacement. An actual input-funnel test checks owner-mismatch refusal; an actual picker hook test delays activation, changes focus and checks the captured identity. Ajv independently validates the routing outcome table. `20261227T151404010Z-3044-51ukzv` passed 20 tests across three files. The current-release browser and full TypeScript build were not run.

The existing scope test fixture was missing locally and untracked in the Git index. Authenticated g1-m20 and g1-m21 both supplied the same 384 bytes, SHA-256 `a11b64792b2f94475e53fec44a0c2cd6177c2bce45ff2537cd5b0807aa78a8a5`; its en/de fields match the live test. It was restored with exclusive create without replacing an existing file. The previously stale test harness now uses the current switch and stable-action interfaces and the current localized failure wording.
