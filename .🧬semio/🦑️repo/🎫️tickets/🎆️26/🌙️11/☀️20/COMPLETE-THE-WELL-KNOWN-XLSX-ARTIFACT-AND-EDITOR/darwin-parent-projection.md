# Optional Darwin Compiler Parent

The machine policy declares a `darwinCompilerParent` store with 450 basis points, but the active partition budget omits the optional parent. Validation previously rejected that exact absence before platform projection. The validator now allows that one optional missing partition, merges its weight into loose when missing on any platform, and retains it on Darwin when declared. Unknown and duplicate partitions remain refused, and dedupe targets cannot name a missing partition. Language-neutral cases compare projections with SQLite and cover missing, declared, unknown and duplicate cases.

The managed focused test did not start: the live tool import lacked `withFixedFundedMountedParentV1`, and the stored fallback failed the old machine-budget validation during admission. No installed generation was published and no admission bypass was used.
