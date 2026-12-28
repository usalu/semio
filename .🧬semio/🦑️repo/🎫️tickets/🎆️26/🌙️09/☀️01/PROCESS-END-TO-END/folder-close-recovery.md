# Folder close source recovery

The live ShellHost close-document consumer imported the absent folder-close.ts and had SHA-256 a33c5cec901e581c23d1df96974fc1e4083a456638a372fb47b22decdf9a0acd. Fleet peers g1-m01 and g1-m14 had the same consumer digest and identical 2,921-byte folder-close source SHA-256 4d81f31086f241cc3a04796b4b603ea8f01d2f3a0b85a2287d3a33fe9c6f33c1. The source was created exclusively after verifying the current consumer and both peer copies. The older g1-m11 consumer differs and had no file; it was not mixed into this repair.

Official React long run 20261228T045920596Z-65222-5ugh17 passed all 31 tests in saved-state lifecycle and program-retirement callbacks, including exact folder custody, worker close commit, cancellation and replacement generation. No Pages files or Release build were touched.
