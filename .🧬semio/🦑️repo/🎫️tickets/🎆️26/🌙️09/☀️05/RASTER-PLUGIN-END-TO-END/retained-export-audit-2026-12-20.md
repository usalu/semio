# Retained Export Audit

A narrow static audit of the list-editor and retained root found no additional definite missing exports adjacent to the known `retained_pair_key_byte` and `retained_pair_key_len` failure. The diff module defines `RetainedKeyBytes`, `RetainedListDiffApply`, `ListNest`, and `RetainedNestedList`; list-editor exports all four, retained exports the first two, and the patch macro accesses the nested pair through `retained::list_editor`. The missing pair is also consumed by Puzzle 2D and 3D document models, so its public path must remain available. Concurrent changes may alter this finding.

The Hub descriptor publication verifies an exact production emitter invocation and its artifact digest through `🌎️hub/🏗️bootstrap/🎭️actors/🟦️.ts`; this narrow review did not prove the emitter's complete dependency closure. No compiler was launched and this is not a successful build verdict.
