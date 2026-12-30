# Clipboard style dependency change

Copy now collects DIMSTYLE text styles and LTYPE dash styles. Paste resolves each dependency by name through the existing table policy and rejects missing or wrongly typed dependencies instead of retaining a source handle. Existing destination records of the same name remain authoritative.

The neutral JSON fixture and Rust regression exercise a dimension with a text-bearing linetype, verify both records reference the imported text style and check its font. The existing committed-edit helper also encodes and decodes the resulting DWG, comparing all logical objects.

Validation: the targeted repo test was submitted but waited on machine capacity; no passing result is claimed. Independent third-party DWG reading and collision cases remain to be verified. Blocker g1-m17-424 records the capacity issue.

SQLite independently verified the fixture’s name-based destination relationship both when the text style is new and when the destination already has the name, in repo run `20261227T004617829Z-50403-r2n0dy`. This permutation models table resolution independently; it does not read a written DWG.
