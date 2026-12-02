# Settle-helper Fanout Failure — 2026-12-01

## First failure and current source

The original settle-fleet-1.log failure was in semio-hub-space-app tests, not in the settle helper itself. The first missing WorkflowEngagementInputSetting import is now present in ⚙️engine/🪐️space/🧪️tests/🔬️unit/🦀️.rs:215 along with ActiveNodeSetting, FocusedNodeSetting and SpaceIdSetting. A later space-tests-4.log shows the app library tests did compile and execute: 18 passed and 16 failed. The original missing import is therefore historical, not a current API correction. The runtime failures remain separate Space test problems, and no new test was run.

## Later concrete compile blocker

The subsequent space-tests-5.log shows semio-hub-space-laws fails to compile. One diagnostic remains directly supported by current source: the separate laws crate depends on semio-hub-space-app with feature testkit, and its delete-selection test imports semio_hub_space_app::unit_tests::context::dispatch_settled, while that helper is currently pub(crate) at ⚙️engine/🪐️space/🧪️tests/🔬️unit/🦀️.rs:67. Its owning app crate must expose that fixture helper as pub under the existing testkit gate for the external laws crate, or move the helper to a shared testing crate and update both sides. This is a test-support visibility correction, not a missing production settle API. The same historical laws log reports eight further errors including missing setting imports, parse_document_pack's third argument, absent HomeApp::initial_snapshot, and EntityIdentityAuthority type mismatch; each requires rechecking current source before proposing corrections. Fixing visibility alone does not establish a green fanout.

## Relevance to sourcing

The sourcing component's direct Cargo manifests reference semio-hub-sourcing, its editor/viewer apps, curation, stdio and framework crates; they do not directly depend on semio-hub-space-app or semio-hub-space-laws. The failing app module is gated by cfg(test) or feature testkit, and the laws package enables testkit for Space tests. This failure blocks the Space portion of the shared settle-helper fanout, not by itself a normal sourcing component build or sourcing command. Transitive dependency exclusion has not been proven by a resolved Cargo graph; no build or graph scan was run. The remaining 116 fanout packages and transitive wrapper users are not thereby verified.
