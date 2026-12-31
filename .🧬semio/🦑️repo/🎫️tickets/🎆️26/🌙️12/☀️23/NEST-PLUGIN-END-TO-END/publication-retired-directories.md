# Files-only publication shrink

The existing owned destination was updated in place: obsolete files were removed after the manifest replacement, but their parent directories remained. The native publication proof correctly rejected those extra directories. Some stale empty directories had survived an earlier generation and were no longer represented in the prior manifest, so pruning only the immediately prior file names would not repair the destination.

The generic publisher now traverses the owned destination under its retained exclusive writer after an in-place replacement, removes only empty directories outside the new file ancestry, checks cancellation throughout, and yields progress every 64 directories. It never follows symlinks or removes nonempty foreign content. The strict published generation observer is unchanged and still refuses unexpected entries. No managed output was manually changed.

The language-neutral fixture exercises a shrinking nested hierarchy with additional stale directories and a foreign nonempty entry. The initial focused test reproduced `Published generation inventory changed`; after the repair it passed both cases, with SQLite independently checking the expected acceptance. Existing settlement and shrink tests together passed two tests and 48 assertions via the repo tool bridge. Full production release validation belongs to the coordinator.

Changed files:
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🧪️tests/🧹️shrink/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🧪️tests/🧹️shrink/🟦️.test.ts`
