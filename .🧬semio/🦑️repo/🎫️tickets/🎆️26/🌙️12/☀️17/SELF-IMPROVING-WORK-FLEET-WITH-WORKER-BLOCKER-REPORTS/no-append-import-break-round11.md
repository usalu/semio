# 🧷️ Live tree import break: no-append funding refusal (round 11)

- **Symptom:** from 12-20 15:50 `repo` started on the stored generation on every machine: `Export named 'readSettledNativeFundingNoAppendV1' not found in …/💾️storage/🟦️.ts`. `fleet run` worked only through the stored fallback.
- **Cause:** two tickets implemented the same refusal in parallel. The storage owner was rewritten at 15:50 with `settledNativeNoAppendFundingRefusalV1` (documented in `dec20-sealed-held-export-owners.md`), while its importer, saved at 15:29, still named the other version.
- **Fix:** the retirement contract now asks the documented storage owner, which already checks error identity, join, append and settlement. The refusal's cause is typed `Error`, as the owner raises it. The extracted-runner test binds the same owner.
- **Verified:** `funding/no-append` 2/2, `retirement/contract/no-append` 8/8 and `bounded` 6/6 pass.
- **Open:** `💰️funding/🚦️no-append/🟦️.ts` (the decision of the other version) now has only its own test as a user. It is left to its author.

## Files
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/♻️retirement/📋️contract/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/💰️funding/🚦️no-append/🧪️tests/🟦️.test.ts`
