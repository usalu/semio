# Public Target And Caller Context Execution — 2026-11-04

## Implemented Contract

Public action_prepare and action_invoke expose a closed target record with instanceId, pluginId, appId, artifactRef, windowId and modeId. Caller context embeds the canonical framework ResolvedPluginViewState schema with local references inlined; locale and terminology remain mandatory when context is provided. Both public mirrors were regenerated with the existing native script renderer. All twenty original numeric float tokens and the two float spellings inside descriptions were retained.

The gateway validates explicit selectors through the channel before the initial history read. Catalog ownership constrains plugin/app/mode, shell selection checks the published instance census, and the headless route uses the existing registered canonical document owner. No raw arbitrary native guest ID is accepted. Unknown, foreign or ambiguous selectors return typed failures.

ActionAdapter reuses a normalized target identity outside the catalog slot namespace, caps the session directory at 4096 entries and never evicts a live identity. Context is carried separately per PureCommand, so a later caller cannot replace prepared operations or caller preferences. The directory is reclaimed with its gateway session. Prepared actions retain the selected instance through revision validation, commit, rollback, cancellation and undo. Handle-only invocation rejects capability, input and context overrides. Artifact lookup reads typed directory metadata and refuses several candidate guests instead of choosing one.

The private command has an optional actual ViewModel. Native execution owns its typed PureCommandRequest envelope and guest projection. Attached execution retains caller context in the deferred plan without running a preview for output. At commit it uses the existing input ledger, cancellation and host-effect funnel. Shell window coordinates are projected through the established host-to-guest mapping only after validating the selected instance, actual retained mode/window roster and authenticated session identity. Omitted fields come from the genuine retained view; caller locale and terminology are preserved. Caller context cannot switch the mounted mode or replace authenticated identity.

context_resolve now requires an explicit supported locale. GatewayBackend.resolve_context takes that locale instead of fabricating English, and source journey/client/test callsites supply their chosen language.

## Verification

The initial neutral AJV test failed because the old public action schema rejected target/context. The completed source suite passes 32 tests, zero failures and 267 assertions through repo tools exec --light bun: public target/context and explicit locale with the first-party walker plus independent AJV; eight ownership cases through an independent SQLite relational oracle; private command context preservation; the production bridge action/command/export/cancellation suite; and public untrusted result mirror/hash laws.

A native shell quick test consumes the same ownership corpus through actual ShellArtifactChannel.select_target. Native execution and byte-exact native schema emission remain under the coordinator's real Cargo gate; source tests do not substitute for them.

The genuine Windows root test source closure measured 24 files, 260698 bytes and 3571 active lines after obsolete historical docblocks were replaced by precise current contracts. Declared byte, file and line limits remain unchanged.

Actual nonlight TypeScript checking was executed. The broad dependency closure initially reported 632 existing errors and no owned diagnostics. The expanded final check exposed one owned PluginViewState-to-ResolvedPluginViewState mismatch; the boundary now validates genuine retained state through the existing canonical parser. The follow-up actual nonlight check completed with 632 dependency-closure diagnostics and zero diagnostics in the changed route, program invocation, input ledger, main input funnel or shell command codec files. Full workspace TypeScript success is not claimed.

## Files

MCP root: 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp.

- 🦀️.rs: public target/context admission, explicit locale, accurate facade documentation.
- 🔀️dispatch/🦀️.rs and 🔀️dispatch/🔌️channel-port/🦀️.rs: selected identities, typed artifact lookup, immutable prepare context, private port fields and handle overrides.
- 🐚️channel/🦀️.rs: live census ownership, sticky selected target checks and exact command context encoding.
- 🏠️workspace/🔀️routing-and-shell-routed/🦀️.rs: target-aware routing and canonical artifact selection; subsequent folder persistence changes belong to the launch executor.
- 🧬️schema/🧭️core-and-mutation-tool-schemas/🦀️.rs, 🧬️schema/🔣️.json and 🧬️schema/🟦️.ts: canonical public shapes and mirrors.
- 🧭️protocol/🦀️.rs, gateway backend implementation/delegate and explicit locale journey/test callsites: no invented language.
- 🧪️tests/🎯️target/🔣️.json and 🟦️.test.ts: neutral corpus, first-party/AJV/SQLite and private codec laws.
- 🐚️channel/🧪️tests/🔬️quick/🦀️.rs, shared payload fixture, shell-channel test-only internal dependency, and existing workspace private command constructors: coherent Rust callsites and native ownership regression.
- Framework 🤖️mcp/🐚️channel/🟦️.ts and its owned schema: private context input.
- ShellHost/🌉️agent-artifact-route implementation/schema/fixture/tests, 🎯️input-ledger, 📨️program-invocation and 🖱️shell-actions/🧭️input-funnel: retained deferred context, owner validation and guest-coordinate projection.

## Boundary With Folder Persistence

The selector work exposed that folder-created bindings previously carried document=None and deterministic app-slot snapshots could miss a selected guest. Explicit routing refused such a binding rather than pretending a genesis guest was its persisted artifact. The coordinator assigned durable folder canonical binding, reopen, event persistence and exact selected-guest snapshots to the launch executor. This report does not claim that separate acceptance gate has passed.

The typed artifact_instance lookup currently requires an explicit artifactRef in target metadata. Instance-only live selection needs its resolved census artifactRef recorded before multi-instance artifact snapshot acceptance can be claimed. The coordinator was notified to include canonical resolved selection metadata in the snapshot owner's completion/audit.
