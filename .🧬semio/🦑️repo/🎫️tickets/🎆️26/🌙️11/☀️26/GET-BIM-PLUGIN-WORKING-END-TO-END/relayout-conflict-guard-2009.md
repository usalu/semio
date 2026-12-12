# Relayout aside destination conflict

The resumed migration previously skipped its source rename when an aside was present, then mounted a shard at the source without checking whether the underlying home directory was occupied. Actual read-only samples `20261210T200811943Z-77067-1g6rdn` and `20261210T200821157Z-77108-kn8zsb` found both physical home directories populated, including overlapping names; no safe merge follows from those facts.

The relayout owner now checks the entire planned set before any ensure, rename or mount. An aside with a nonempty or nonphysical unmounted destination, a nonphysical aside, or an unexpected mounted target without a ledger entry returns a schema-declared `aside-destination-conflict`, zero moved bytes and no effects. An absent/empty unmounted destination and a mounted recorded shard retain normal resume behavior. Existing mounted-shard identity policy is unchanged. The guard does not reconcile or delete either real tree.

The conflict fixture failed before the change `20261210T200834734Z-77167-yv1hwe`. Full original and new image tests passed `20261210T200905442Z-77312-11zdja` (10 tests, 522 assertions), including schema/independent Python model and cancellation/resume coverage. Added file and symlink refusal cases passed together with the occupied directory test `20261210T200940989Z-77617-vrc6c5` (2 tests, 15 assertions). No live relayout was run.

Live source SHA-256 sampled in `20261210T200947219Z-77651-e4ego6`:

- Owner `e0017b3250c3d154d59c1608ead30ff27d10957f228da809b8a476f332ab4adb`
- Refusal schema `71eeec1516842cdd2921308f08b65d2718b5f301573c5e72e4036b13a18ed3b4`
- Language-neutral vectors `7b790029147336b07a4a0b8f0986dc82b931055858f63f4d9f1b824258e12869`
- Tests `cfeaef7d5fcf2d16263c2010a3772170dbaf52e395592df8f0a3d7ab2937c0a0`
