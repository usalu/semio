# Live release wiring recheck

Read-only source inspection before 83471 capture; no tests or compiler started. Received-cut BuildScript is present and calls `buildViteArtifactWithInventoryV1` under the cut channel; the DWG pack owner calls `withViteArtifactInventoryV1`. Prepared selection passes `selectedEmitterPin` to component builds and activation; activation passes it to the prepared session, which passes it to the completion reader. The release-capable emitter pin type is present.

The native kernel contains ClipboardOriginalSource, ClipboardSource, ClipboardSourceOrigin and Effect::ClipboardWriteFromOperation. The public framework Rust façade reexports the three types. No requested wiring was missing at the instant of this inspection. This does not establish that the subsequently captured snapshot contains the same files or that the compiler, browser and staging succeed.
