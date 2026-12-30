# Explicit browser assets in distribution linkage

The Vite distribution already rechecked linked JavaScript and TypeScript at its physical publication boundary. The linker treated CSS, query assets and static Vite asset URLs as external without recording their content. This allowed an observed asset to change or disappear during publication without tripping the existing recheck.

The actual distribution linker now records direct relative asset imports and static relative URLs expressed as `new URL(path, import.meta.url)`. It includes recognized media, styles and explicit query assets. Worker entry linkage keeps its separate existing path, and generated products remain under their existing owners. Candidate assets must resolve under the physical workspace. Their bytes are hashed incrementally through a cancellable stream. The existing paid Vite recheck consumes these observations before launch and before artifact publication.

The three neutral witnesses went red for CSS, a static SVG URL and a raw text import. Independent esbuild outputs each changed when the input changed. The actual linkage suite then passed 10 tests and 39 assertions, including disappearance and same-length edits. Scoped strict TypeScript passed.

The first live authored Remodel graph traversal after this change linked 2,466 modules in 5.625 seconds and rechecked the measured files in 127 milliseconds. It reported two shared-tree ownership regressions: the archive file-retention export and a missing supersede ownership module. Those are independent of this asset extension. The fixture script records both diagnostics and does not produce a candidate.

This adds coverage at the two existing verification points. It does not claim a recursively complete CSS import or asset dependency graph, provider identity, immutability during Vite's execution, or a full release build.

At 15:29 UTC the restored transfer and supersede ownership passed the same live Remodel linkage fixture, with 2,467 modules and zero unresolved files or exports. Under concurrent test load that traversal took 7.575 seconds, followed by a 1.123-second unchanged-source recheck. This remains an authored graph verification, with no native or site artifact produced.
