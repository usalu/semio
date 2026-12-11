# Artifact Link Paid Receiver

The existing ArtifactLink owned receiver moves target, custom pin and role out of the original inline record after validating all branches. Its pin preflight now rejects records with more than five fields before inspection and validates bounded shapes without allocating error strings on malformed input. Unknown IDs, wrong branch fields and wrong types still fail before moving any source value.

Added a neutral all-branch test of the actual move helper and malformed source preservation, plus a native Layout framed-Pack carrier test that checks same-source custody, authentic link content and paid closure/retirement. SQLite JSON independently checked the snapshot pin fixture including 64-bit size and Unicode role. Rust tests were not run because the shared native build queue is already capacity constrained. Whole LayoutSnapshot receiving still depends on paid QuestionDictionary validation; hosted hydration remains incomplete.
