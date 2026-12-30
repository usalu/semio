# Manifest publication link

The module loader imports createManifestPublication, but its relative module was missing. The helper owns the unregister callback returned by ActivationRegistry.registerManifest. It registers once on publish, refuses publication once disposal begins, and releases at most once only after the caller finishes disposing. Failed registration may be retried. The registry callback itself removes only the same registered entry, protecting a later registration.

The language-independent feature and Bun tests under 🧑‍🎨engine/🧪️tests/📣️manifest-publication cover these lifecycle cases. The focused run first failed at the missing import, then passed all three tests after the helper was created exclusively. The release build must still validate the full module graph.
