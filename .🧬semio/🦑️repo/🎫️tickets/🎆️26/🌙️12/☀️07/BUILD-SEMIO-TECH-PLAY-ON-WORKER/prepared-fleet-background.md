# Prepared fleet collector background fix

The cache-images fleet collector passes its inherited environment to its worker without setting `SEMIO_CACHE_BACKGROUND`. A foreground environment therefore selects foreground image retirement; the existing cache GC launch path sets this flag to `1`, and the idle retirement path uses the bounded no-wait admission mode. The proposed owner change sets the established flag after the inherited environment, including when that environment supplied `0`. It changes neither general lease fairness nor manual foreground collection. A separate possible race between an idle probe and a later writer acquisition has not been established by this patch.

This ticket-only unified patch has the focused test first, then the owner change. It injects the existing start port, verifies the emitted flag overrides `0`, and checks that the actual retirement-mode selector maps it to idle while `0` remains foreground. No live source was edited, no promotion or build was started, and neither a red test nor a green test was executed. Apply only after rereading the then-current files and reconciling any peer changes; do not blindly overwrite them.

| File | Exact base SHA-256 | Proposed SHA-256 |
| --- | --- | --- |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧪️tests/🖼️cache-images/🟦️.ts` | `e1407e3d4b2bf33e92400d3ba76c412e4cf7d75d68fc911adb0735ac89f4f935` | `e2b5776d6b27bff976b5018b9b1291e1019f4a73ea4bdb92000a5841976c5cdc` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🖼️cache-images/🟦️.ts` | `7f9fae9bffb71c3cb6f61aacada3fff5bf4ef2ac718d4b851a0ff8ab41837bcf` | `d1a0e613418c9bb3a11447e930aafcdd57025afcd8f47588f0a913314d74cb94` |

Patch: `prepared-fleet-background.patch`, SHA-256 `0d7d24ea7cb9715efb57d4f81c52b50a0f34919b6695a03ca6e0424f1321887e`. Verify with the repository-managed focused Bun test for the cache-images fixture after applying to a coherent source, and retain the injected port (no real collector or image operation).
