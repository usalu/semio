# Native Decode Facade Audit

The retained managed source root f7e6222e6d6b lacks the plugin-root NaturalFileDecodeFailure re-export. In the searched Stdio release tree, TXT, PDF and XLSX controlled decode import that same canonical name; changing only TXT would leave the other two unresolved on that snapshot. The current live plugin facade has restored the root re-export, so consumers should remain unchanged and a fresh authenticated source capture must include it.

For the related controlled decode import list, the frozen facade explicitly supplies NaturalFileDecodeCursor, NaturalFileDecodeOwner, NaturalFileDecodeProgress, NaturalFileDecodeStep, NaturalFilePagedSource, PluginLifecycleStep, StepContext and NATURAL_FILE_PORT; its root framework glob supplies MediaError and ToolExecutionContract. No additional missing name was established from that import set. No source was edited, and no Cargo run was started.
