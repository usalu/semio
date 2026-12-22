# Exploratory published BIM guest route

No supported normal development entrypoint was found that accepts an explicit earlier published BIM guest as an input to a newly repaired React runtime. The React --serve-existing branch selects the global published playground catalog and calls ActivationScript then ServeScript.runExisting; it has no guest artifact selector. Its actual selected publication, source verdict and host runtime would need separate verification, and it cannot be assumed to combine the earlier guest with the repaired runtime.

The retained browser completion route requires issued retained source, selected component completion and emitter provenance under the same cut. The existing Node/Chromium guest fixture consumes a completed authenticated publication through the real guest bridge but is a guest test rather than the repaired React shell. Neither accepts arbitrary old raw Wasm with a substituted receipt. No browser, build, storage or artifact was changed.
