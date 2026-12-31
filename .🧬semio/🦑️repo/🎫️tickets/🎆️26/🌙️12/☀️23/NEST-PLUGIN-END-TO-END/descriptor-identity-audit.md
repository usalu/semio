# Nest release descriptor identity audit

The held local-site proof compares the authored pair under the issued frozen source root byte-for-byte with the retained model after compiler provenance verification. The source root is the release cut, not necessarily the live checkout.

The retained generation 373914aefd188b4fb9300251 under /Volumes/SemioBuild/state/b/p/m/browser/release/component-models/68a960d7d340191bcdd9a9a5 exactly matches the live pair in 🌎️hub/🧩️compositions/🪺️nest/🧩️component:

- JSON: 858807 bytes, SHA-256 b40d3b7879c8b715531d9102d04f5c5bfb5c69fa2d8a48699dd174ee80038197. Parsed structures have zero differences.
- Pack: 251785 bytes, SHA-256 cb2b675a6632fd38c3fa15055ae1af6b06c1f1c0571c6b8874a000093ef9f7c8, also recorded as semanticDescriptorSha256 in the receipt.

Neither descriptor appears in compiler source rows. Provenance can therefore match while the frozen cut has stale authored descriptors; the separate held byte check catches that. A cut captured before refresh remains stale after the live pair changes; recapture after the pair is current.

The descriptor owner is plugin/🖨️describe/🧩️component-stage/🟦️.ts: shipped verify refuses drift, while write mode replaces the pair. Its diagnostic gives repo run workspace:components -- describe nest; release profile and snapshot source options are supported. Refresh descriptor-producing changes before capturing the release cut; do not rewrite an issued frozen source. Local-site proof tests include descriptor.test.ts and held-integration.test.ts, runnable through repo test-file -- <path>.
