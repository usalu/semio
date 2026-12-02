# Draw Load Effect Fixture Audit

The focused linked run reports missing loads in the two example archive laws and the SVG import law. The archive helper filters exclusively for `Effect::LoadDocument`; the SVG law does the same. Typed-operation publication explicitly converts that effect to `Effect::LoadOperationDocument` with the original receiver, operation, generation, sequence and attempt, while preserving Pack and SPR. The existing shared `artifact_app_laws::load_document_effects` and pane smoke fixture accept both variants.

The current tests therefore have a concrete stale effect-variant match. Update their extraction to handle both, preserving the actual bytes and checking typed origin where the law requires it, then rerun the focused laws and archive completion. This source evidence explains the missing match but does not itself prove the effect was delivered in the failed run or prove the complete production load route.
