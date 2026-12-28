# Local-site descriptor proof

Added `📦️model/📸️local-site-proof/📄️descriptor.ts` with `requireExactLocalSiteDescriptorV1`. It accepts the authored and held JSON/pack byte pairs and refuses with `Exact authored local-site descriptor required` unless both pairs have equal lengths and identical bytes. The existing caller still performs its physical path, checkout provenance, model receipt/recheck, and frozen-source authority checks around this comparison.

Added the missing adjacent `🧬️schema/🔣️.json` as a closed version-1 object envelope with one to 256 models. Array members deliberately have no duplicated intent rules: `withLocalSiteModelsAtSourceV1` still calls `readComponentModelIntentV1` on every member and enforces release mode and uniqueness.

The local TypeScript parser reported no descriptor syntax diagnostics. The actual descriptor module was transpiled and exercised on equal pairs and differing JSON, pack, and length; all refused/accepted as expected. Independent AJV checks covered a valid envelope, version mismatch, missing keys, extra keys, empty and oversized arrays, and confirmed that member validation remains delegated. Temporary transpilation output was removed.

The existing `held-integration.test.ts` passed through `repo test-file` (1 test, 12 assertions), including issued source custody, held model rechecks, and JSON/pack mismatch refusal. The source snapshot could not be sealed because an unrelated flow-task receipt import was absent in that attempted cut; the tool explicitly ran this test on the live tree. This is not a frozen-cut verification. No native build or browser-site generation module was changed.
