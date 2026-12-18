# Document Witness Delegate

The original mounted app wrapper still implemented the removed single-value `document_incarnation` method. The authoritative `PluginApp::document_witness_state` exposes the pair of document incarnation and store generation; the live VCS app supplies that pair from its child composition and store, and the reactor's wire admission checks it consistently before and after observation. The wrapper now forwards the same pair while its original app is live and returns no witness after physical closure. This preserves the authoritative allocation and does not synthesize either generation.

The coordinated v88 integrated preflight finished successfully. No separate native execution is claimed.
