# Wire projection work bounds

BorrowedWireValue now quotes its synthetic record root and delegates nested view and key bounds to the original DslValue DslField implementation, with checked wrapper overhead and original invalid-path refusals. The source-independent DslValue bound follows its ordinal path and directly indexes array/object storage.

BorrowedDiagnosticsWireValue has a conservative fixed work bound of 32: its authored diagnostic and scope key traversals visit at most six and five fixed fields, and variable diagnostic and expected vectors use indexed access. The view and key quote reject impossible outer paths and excessive depths without inspecting the source. Both owners retain the default funded operation that pays the quote before accessing the original.

Neutral schema, SQLite and source checks passed 2 tests / 9 assertions in run 20261228T155510718Z-43799-ggcnc6; Rust tests for exact and one-short view/key grants were added to each existing owner suite but not compiled or run. The current wire source hash is a3fc080e1cda90440f32b2c0a346328430a849fd6704fb0f2ea4e6a563835d77; diagnostics source hash is addf87ab4781b85f4ed12280535385aa1b77719b0c1222841696c4fd9a4ac9fb.

The store PackValue and FieldPackValue wrap arbitrary ArtifactCanonicalJsonTree implementations. That trait has no work quotation or funded accessor seam and includes paged/persistent and custom owners, so it remains fail-closed pending a real canonical-tree accounting contract.
