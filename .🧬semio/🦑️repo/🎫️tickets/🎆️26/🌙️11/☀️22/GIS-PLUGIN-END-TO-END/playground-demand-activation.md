# Playground Demand Activation

The normal s React playground enabled prefetch for the host playground and consequently started missing installable components in sorted order, including unrelated Animate, before a user requested them. The Vite builder now passes the existing prefetchMissingComponents option as false. Non-host variants already received false; build behavior is unchanged.

The existing activation stream still handles requested component readiness, closure building, progress and cancellation. The initial host activation and replay logic are unchanged. Existing running Vite processes must be relaunched to load the configuration.

The language-neutral fixture covers host and non-host values. A focused test uses the third-party TypeScript parser to inspect the actual Vite plugin option and evaluate the fixture: it failed for the host before the change and passed after. The focused builder and existing activation/replay suites passed together: 5 tests, 21 assertions. No heavy build or browser restart was performed.

## Activation follow-up

The generated live catalog has one host target, space, and one non-app host playground variant, s, with no aliases. The empty or undefined filter and direct space plugin filter also satisfy the host predicate. The normal launcher selects and builds the boot component closure before Vite starts; Space handles createStudio by registering an ephemeral local studio and navigating to it, without a separate component demand.

The first inspection overstated the artifact-open path: the React on-demand activator previously called the dev source, which only probes the staged module, while no client opened the existing plugin-modules.activation job. A dev host on-demand activation now opens that exact page stream before the existing installer. It forwards finite progress, propagates refusal, closes on cancellation and keeps existing server-side singleflight, source checks and replay refusal. The guard excludes production and non-host variants.

The neutral route-outcome fixture is checked by Ajv and exercised through the real stream frame codec, with cancellation and a source integration assertion. The focused client and existing server/replay tests pass: 7 tests, 43 assertions. These use a simulated endpoint; a cold real-browser materialization has not been run, and the current shell was not restarted.

The full host registry also made the old deferred-candidate computation empty: host-mode activation now selects catalog entries with declared activation events. The Vite receipt watcher formerly reloaded on newly published IDs and could race a built-event auto-install against the requesting installer. Exact owned receipt identities are now registered immediately before direct or instance publication; in demand mode only, those rows do not trigger reload or auto-install. External additions, removals and changed fingerprints retain their notifications. Prefetch-enabled callers retain their existing notifications.

Focused coverage after these changes: 9 tests and 50 assertions across client, receipt delta and existing activation/replay suites. Ajv validates neutral receipt and request fixtures. TypeScript transpilation of the five changed runtime files reported no syntax diagnostics; this was not a semantic typecheck. The live browser, a cold materialization and real multi-client stream remain unverified.

## Concurrent installer follow-up

An external availability event or initial install could hold the shared operation set when a demand install arrived. The installer returned in-flight, which the activator treated as success. A cancellation handler also targeted whichever install controller happened to hold that ID. The demand path now waits for the existing per-plugin operation to release and retries; a caller signal is bound only after its own installer acquires the operation. The operation set wakes waiters on its normal release event, with no polling.

The kernel singleflight previously bound the shared activation to its first caller. Each joined caller now withdraws independently; the last withdrawal cancels the shared work, and explicit cancel still cancels it. Focused ownership, failed outcome and settlement tests plus the existing React/WGPU activation suite passed 29 tests and 154 assertions. No heavy build, semantic typecheck, browser restart or live concurrent activation was performed.

A synchronous status callback could abort the first caller before the join listener was installed. Join now checks the signal after listener registration, and the activator documentation describes last-waiter cancellation. An Ajv-validated neutral regression timed out before the fix and passed afterward; the combined activation suites passed 30 tests and 157 assertions.

## Studio Workflow Catalogue Drop

The React flow drop dispatches spawnApp, whose Studio guest resolves its own app registry before producing the workflow-artifact effect. A cold plugin was therefore rejected before the latter effect could request it. Signed Studio input now validates the exact catalog plugin and coordinates, awaits its on-demand activation, resolves the exact app in the installed manifest, and awaits the existing setAppRegistrations command on the same signed Studio actor before the single original spawn dispatch. The guest registration adds rows without clearing unrelated apps. The Space ID and epoch, identity, actor and effect owner are rechecked around the asynchronous steps. The later workflow-artifact effect also prepares a cold plugin before resolving its app and retains catalog/schema checks and the existing creation owner.

The JSON scenario fixture is validated with Ajv. Focused preparation, cancellation/unavailable, ownership, ordering and source wiring checks passed: 3 tests and 22 assertions. TypeScript transpilation of the two edited integration files reported no syntax diagnostics; semantic typechecking and a real browser cold build were not run. Effect ownership has no abort signal; a retired owner prevents registration or creation after each await, while activation is cancellable through the existing activator control and may otherwise finish in the background.
