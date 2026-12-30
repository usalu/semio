# Locked photo reference selection — December 28

Valid Sourcing photo references now explicitly author pickWhenLocked: true while remaining locked. The generic WorldReferenceRecord carries the optional boolean through the World3dHost reference mapper. The scene lane uses parseJsonArray directly, so no additional reference DTO or filtering owner was found. The host handler permits the exact authored interaction ID and granularity only when a locked reference has boolean true; it rejects hidden or absent references and preserves ordinary locked selection behavior. The no-domain path likewise permits the opted-in reference and keeps ordinary locked behavior.

The language-neutral fixture exercises the actual extracted host mapper and selection callback with the actual interaction-target and action-argument helpers. It covers opted locked, ordinary locked, unlocked, hidden, malformed truthy consent and no-domain cases; the Sourcing projection mark is checked in source. The light Node harness passed 8/8 after red tests on the missing mark and on non-boolean consent. The infinite-world layer and its pointer tests are owned separately by the coordinating agent.

The Rust projection was not compiled or executed, and the full browser path was not run. No native compiler, graph, or Chromium was started.
