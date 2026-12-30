# Cached native DWG browser route search

On 2026-12-27, a bounded read-only search of the local browser product cache, retained compiler cache, pre-existing /private/tmp entries, and the Pages checkout found no complete native DWG browser output or recorded successful launch. The Pages checkout contains only CNAME, README and .git at its root. The prior native-browser report explicitly records that the real site scenario had not run.

The release and prototype component-model receipts at .cache/b/p/m/browser/*/component-models/8239d4335fedfd32295e84b6 identify semio:layout, not DWG. Other cached browser modules found were Layout and framework editor, surface and node graph packages. Two retained optimized core wasm files under ~/.l/3f08/x/p-16c1dec9/m/components/stages/optimize are only 1092 and 436 bytes and have no DWG component identity or browser package. The search was bounded and does not prove that no artifact exists elsewhere.

The fastest evidenced route is to allow the already-running managed source-cut build to finish its remaining generated stages and component/package, stage its actual DWG output, then run the independent native-browser verifier against the resulting origin. No new build was started by this search. A cached Layout launch or a syntactic check cannot substitute for a DWG browser proof.
