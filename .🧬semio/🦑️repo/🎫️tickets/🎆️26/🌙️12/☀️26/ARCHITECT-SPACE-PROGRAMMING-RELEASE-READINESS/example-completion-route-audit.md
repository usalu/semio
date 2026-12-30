# Example completion route audit

Packed proof 20261228T195438687Z-60975-ta26yq reports a setActiveExample completion-unconfirmed refusal and a trace-store exception before readiness. Its diagnostics do not include the refusal detail, route, operation token or timestamps; the order of the collected messages alone does not identify which branch refused or prove causality. The frozen Architect guest positive completion path was not observed.

The current direct scoped actor branch unconditionally refuses setActiveExample before guest invocation with detail “example choice publication is not bound” (program-dispatch/🟦️.ts:83–84). This is an independent missing positive route if the frozen session selects that actor. The funnel chooses it for a live scoped document actor and otherwise selects the plugin route. The plugin route subscribes before invocation, binds the returned operation/generation, waits for completion and exact correlated publication (same file :269–276,303–304,325,352–356). Missing subscription, absent completion, failed publication join, cancellation or retired owner can each yield the same reason.

Existing focused funnel tests pass (20261228T195923580Z-73539-zpo9nh): scoped actors deliberately refuse without calling either command port; mocked plugin invocation reports applied only after the terminal and matching publication both settle. This validates route contracts in a harness, not frozen guest execution or actual packed actor selection. A subsequent proof should capture the refusal detail and actor route with operation and publication observations, then correlate them to the trace exception. No source fix or bypass was applied.

## Bounded refusal diagnostics

The current refusal formatter includes a present detail; the previous packed refusal printed none. If that bundle has the same formatter, it did not take the direct actor branch, which supplies a fixed detail. The local example dispatch now attaches fixed non-payload codes for missing publication subscription, missing operation completion, cancellation, retired owner and unsuccessful publication join. Acceptance and cancellation semantics are unchanged. Focused funnel tests verified the first two diagnostic branches and the existing exact-publication positive case (20261228T200109992Z-77667-zvh3vs). This renderer-only change needs a fresh Play build and proof, not a new native guest build.

The fourth attempt 20261228T195950898Z-74569-9iguuz failed during Vite linkage on a separate missing Scrollable revealScrollTarget export, before a browser could observe these diagnostics. The actual refusal branch remains unconfirmed.

## Fifth proof and join diagnostics

Packed cohort 2b0bfa43bb09 reached the local plugin operation and reported example-publication-unconfirmed (20261228T200211497Z-80104-16igc0), establishing that operation settlement returned and the publication join failed without owner retirement or user cancellation. The trace-store exception did not appear in that proof. This does not yet distinguish a missing terminal, missing effect, failed sink or token mismatch.

The join now exposes fixed, payload-free failure reasons; the input refusal includes the reason without changing its acceptance rules. Focused test 20261228T200657138Z-92241-depzjv verifies terminal timeout, effect timeout, failed sink and successful join. A fresh Play build and packed proof must identify the actual reason before a repair can be justified; this instrumentation does not require a guest rebuild.

## Sixth proof and sink checks

The sixth staged cohort 3fa0668107e6 reported example-publication-effect-timeout (20261228T200758758Z-94952-p8emej): the terminal says one publication but no matching sink effect was registered within the join. A separate setAdjacencyKind command reported a typed-source identity error. Source receipt 20261228T200858439Z-97704-tu9a3q confirms the descriptor's six typed publication Rust sources match live source, including typed-operation-unit f4c29773d79e…. Architect's demo produces LoadDocument, wrapped by the typed publication owner with ExampleSelection purpose and exact token.

The mounted Bun subscriber fixture predated the required operation purpose and failed 9 tests. After adding exampleSelection and its required live choice signal, all nine actual subscriber and host-load tests pass (20261228T201402371Z-11284-e9tef4), including cancellation and mismatch. This is a fixture repair, not an explanation of the staged timeout. Further fixed, payload-free candidate and claim-stage instrumentation passed 20261228T201249502Z-8282-yeb3hf; seventh proof is required to localize where the effect stopped.

The sink's example-effect claim path now records only bounded fixed candidate stages, exposing whether a matching effect was not seen, another operation appeared, or claim is pending/refused/allowed. No payload or token is logged and admission is unchanged. The focused join test passed 20261228T201249502Z-8282-yeb3hf. Seventh run 20261228T201344082Z-10602-0mh7rs remained queued past 120 seconds for capacity; its packed result was not observed during this audit.

## Seventh proof interruption

Run 20261228T201344082Z-10602-0mh7rs acquired capacity and entered Vite, but the memory warden cancelled its script at 4,558 MiB against a 4,096 MiB cap (exit 143) before the browser gate. It produced no candidate/claim diagnostic. No effect-delivery repair is proven by that run. Current source routes typed load effects from both command and continuation turns through the same routeHostEffects function, which claims the exact effect token and publishes it to the unsolicited subscriber; the subscriber claims the terminal witness before applying it. The nine mounted subscriber tests pass on synthetic traffic, but this does not prove the real frozen guest delivered its effect into that route.

## Effect ingress trace

Cohort 63be3853ef38 returned example-publication-effect-timeout-not-seen (20261228T202519677Z-40813-wo9ek8): no candidate reached the matching sink claim observer. This does not distinguish an absent guest effect from transport, subscription or validation failure. Fixed console.debug markers now distinguish route publication/duplicate, subscriber entry, malformed origin/purpose, and admitted example choice; they carry no payload or token. The actual host-custody and subscriber suites passed 13 tests and 95 assertions (20261228T202729878Z-46629-bpbr4x). The proof verifier must capture these debug markers on failure; it presently collects errors and refusals only.

The existing live-proof route uses Vite's dev client and is useful for diagnostic inspection, but no evidence establishes that it serves the exact authenticated staged renderer and guest bytes. A production cohort rebuild plus staged verification remains the established provenance path. No compiled output was patched.

## Staged ingress inspection

Staged cohort 66c6ce6a74a4 reported effect-timeout-not-seen, and no existing ingress markers were captured (20261228T202821636Z-49408-ytv5cj). The verifier's debug capture was enabled and the exact markers exist in retained n2/play/assets/🌐️-G4RocNm8.js. The route marker was conditional on the decoded example purpose, so its absence does not prove that no typed or ordinary document effect reached the route.

Added separate fixed typed-document and plain-document presence markers without payloads or tokens. The actual host-custody routing tests passed 4 tests and 54 assertions (20261228T203439075Z-69962-htzq4x). The verifier must include these markers for the next exact renderer cohort. No guest-side change or production acceptance relaxation was made.

## n4 plain-document observation

Staged n4 cohort 252daa663e60 reported example-publication-effect-timeout-not-seen and one route-plain-document marker, with no typed-document markers (20261228T203643830Z-89919-ahxaft). The generic marker runs for command, opening, timer and continuation turns and does not tie the plain load to setActiveExample. Current producer source wraps typed example loads before outbox insertion, and the reactor serializes the handed-off effect, while the WIT bridge maps typed and plain variants separately. This establishes no precise downgrade point.

A fixed example-command-plain-document marker now records only a plain load on the setActiveExample command turn; it emits no document content or token. Host-custody tests still pass 4/4 (20261228T204042547Z-25892-npxlnl), though they do not exercise that new command marker. The next renderer cohort and verifier allowlist must include it. No Rust change was made; a confirmed guest-side fix would require a fresh component build.

## Normalized typed-load fix

The n5 proof showed a document effect on the setActiveExample command turn. The apparent plain tag was misleading: coerceTurnResult maps raw load-operation-document to load-document while preserving operationOrigin and operationPurpose. The renderer's routeHostEffects checked only the original raw tag, so it forwarded the normalized attributed load as an ordinary effect, bypassing the exact publication sink.

The route now handles both raw and normalized attributed effects under the same activation-owned, deduplicated path and validates origin/purpose; genuinely ordinary loads still pass through. The fixed plain marker also excludes attributed loads. Raw and normalized effects in both terminal/effect orders, exact origin, duplicate delivery, retired activation, ordinary load, missing purpose and foreign receiver passed 6 tests / 89 assertions (20261228T204705627Z-46984-sf5n3q). Actual subscriber and host-load suite passed 9 tests / 41 assertions (20261228T204633474Z-45642-1px0ax). The normalization test uses the same published wireHostEffect function called by coerceTurnResult. A subsequent packed browser proof remains required. This is TypeScript-only; no new native guest is needed for this correction.

## n6 interruption

The producer 20261228T204542239Z-43015-48fdj7 was cancelled by the memory warden while Vite held 4,219 MiB against a 768 MiB grant; the verifier 20261228T204546494Z-43285-1oz7ix stopped on the failed prerequisite. No browser example acceptance was observed. Temporary debug markers remain pending a successful staged confirmation.


## Release live-serve diagnostic preflight

The authored request grammar admits `repo dev playground architect react release --serve-existing`. The release React path selects the published catalog, calls `ActivationScript.run(["architect", "react", "release"])`, and only then `ServeScript.runExisting` (`🎮️playground/🟦️.ts:747–777`). Activation reads the release Architect playground session, canonical `browser/release/modules` and release font/support artifacts; the Vite server reads the current renderer source and requests release-mode engine artifacts with no serve-time artifact producers. This is a plausible on-demand diagnostic, not the packed Programming page or its release acceptance gate; lower process-tree peak is not measured. The ordinary non-existing-only route can run component preparation and therefore cannot be assumed to avoid a fresh guest.

The canonical release module currently has raw Wasm SHA-256 `c1ec8756ea9568fc6e3e587a2d2d4e65d2dd8eac9f07dcd97c7e20b56c4f815c`, matching the documented a2701 browser component receipt (`CONTINUATION-2026-12-28.md`, run `20261228T191656106Z-70452-vf8z0l`). Its artifact marker, session, preview2/shard and physical release surface/editor/node-graph Wasm directories exist; their existence is not an owned-reader or engine custody verdict.

There is a concrete blocker before a useful launch: the production `stagedComponentFacts` and `preparedComponentVerdict` owners, run read-only against that exact canonical release module and current generated S catalog, returned `incompatible` under both default and `SEMIO_DEV_STALE_COMPONENT_POLICY=serve` (`20261228T213011199Z-55937-od71gw`). The source verdict reports 54 changed input files, including six host–guest contract files (`20261228T212938218Z-54690-ugzud9`); activation refuses an incompatible host regardless of stale policy (`♻️activation/🟦️.ts:169–182,207–216`; `🏃️execution/🟦️.ts:90–104`). This verdict is source-contract drift, not proof that this particular effect would malfunction. No supported no-rebuild route was established for current live renderer plus that retained guest, so no serve or browser was launched and no checks were bypassed. The stock n8 release production and browser proof remain necessary.
