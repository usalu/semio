# Snapshot tool freshness

A frozen command maps and hashes its tool entry inside the source cut, clears its parent partition pin and enters a sealed store namespaced by snapshot lane root. A reused lane may have an older promoted pointer. The ordinary drift policy can run that old sealed group while promotion happens in the background, so the entry hash printed for the source cut does not establish that the actually executed tool group matches it.

Changed paths:
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts: a validated root-mode snapshot origin requires the existing exact-current-source admission, which promotes synchronously or refuses exit 75.
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/🚦️trampoline/🟦️.ts: tests a prior lane pointer, refused failed promotion, and successful new exact capture.
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/🧫️fixtures/📜️trampoline.ts: passes current-demand to the real fixture promotion implementation.

The regression first reproduced stale A on changed source B. After the change, A executes when captured; B with a broken promoter refuses 75 rather than executing A; and a complete capture promotes and runs B. The complete proof requires no held or missing source, a non-null tree/structure, successful verification, fresh tree at commit and a receipt with exactSource and capturedAt. Two focused trampoline tests passed, 20 assertions, run 20261226T205757494Z-87619-2d513t; the test uses real fixture capture, store and loader, not a full release.

Source review: immutable test-file uses the same snapshot child/bootstrap path and inherits this exact-source admission. Its existing tool entry pin and nested partition admission are preserved, but previously tolerated incomplete/blocked tool promotion can now refuse instead of silently running a stale tool. No end-to-end immutable test-file or release was run during the active build. Live checkouts retain their existing drift behavior, verified by the focused existing test.
