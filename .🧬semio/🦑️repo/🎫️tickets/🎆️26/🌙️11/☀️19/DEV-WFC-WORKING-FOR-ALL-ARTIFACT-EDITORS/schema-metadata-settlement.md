# Schema Metadata Settlement Type

Renderer compilation reported E0308 in the schema metadata driver. The live matcher stored the unrelated key-frame `Settle` selector while its driver constructed and matched `Settlement::Post` and `Settlement::Release`. The resident metadata field now uses `drive::Settlement`; the separate key-frame selector and all funded Post/release transitions remain unchanged. `repo limits` reported no findings for the matcher and driver. No compiler was run in parallel with the active guest launch.
