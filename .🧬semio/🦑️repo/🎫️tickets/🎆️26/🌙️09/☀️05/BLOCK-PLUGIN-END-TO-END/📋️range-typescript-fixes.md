# Scoped TypeScript compatibility fixes

Replaced constructor parameter properties with explicit readonly fields and assignments in `🔲️pixels/🧱️tiles/🟦️.ts` and `🧾️app-channel/🧮️replay-coverage/client.ts`. Narrowed `FolderImagePorts.request` to the actual callable `(string, RequestInit?) => Promise<Response>` and removed the cast to Bun’s augmented `typeof fetch` in `🏪️store/👷️worker/📁️folder/🫧️images/🟦️.ts`.

The requested generated range TypeScript project passes: run `20261229T161145899Z-18174-oxax2t`. The relevant Bun row encoding and folder image suites pass 18 tests: run `20261229T161247233Z-64524-5fvptb`. No direct ReplayCoverageClient test was found in its owner subtree; the focused TypeScript check covers its constructor typing.

## Expanded renderer dependency fixes

Made erasable explicit fields in the IndexedDB double, World HTTP status error and original-media refusal; changed save icon to existing `refresh`; guarded number localization until the app language exists and kept the numeric spinbutton role precedence without duplicate JSX role. The expanded check run `20261229T162155004Z-98100-tep1du` no longer reports assigned files; it still fails on the separately owned mounted-download test. Renderer World and number-keyboard suites pass 92 tests in run `20261229T162328894Z-71099-r3yecr`; IndexedDB blob-cache suite passes 18 tests in `20261229T162405614Z-3107-ooi9bf`. The requested save-state filter was not included in the two registered renderer test files selected by that run.
