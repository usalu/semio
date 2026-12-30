# CAS collector schema blocker

The CAS dry run failed before determining eligibility: `🏗️build/🧹️cache-gc/🪦️source-cut-products/🟦️.ts:14` eagerly reads `schema.properties.policy.properties.collectingOperation.const`, but its adjacent canonical `🧬️schema/🔣️.json` declares no `collectingOperation` property or required entry. Importing the cache command reaches this source-cut-products module even for CAS. A separate read-only `SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state repo cache cas status --json --language=en` reproduced reference `50a9f915`.

The schema-first repair is to declare `collectingOperation` required with constant `gc`, consistent with the production collector checks at :150-162 and existing `operation: "gc"` fixture/test cases. Strengthen tests to import the actual command module and cover CAS status and `gc --unreferenced --dry-run` routing without collecting, while asserting source-cut retirement occurs only for gc and matching areas. Existing source-cut-products test :103 expects the old `collectSourceCutProductsForArgsV1` call, but command :450 currently calls `collectSourceCutProductsForGcV1` directly; update the test to match and verify behavior, not merely a stale textual spelling. Verify schema loading and focused test, then repeat the exact original dry run.

No collector fix, native build or cleanup was made by this audit. CAS `--unreferenced` is designed to exclude held, pinned, hard-linked and grace-period objects, but because status and the requested dry run both fail before CAS enumeration, the count, eligible bytes, disk-volume impact and sufficiency against the compiler floor are unknown. A successful current dry run and owner-managed capacity check are required; a ledger total or logical object size is not proof of physical bytes returned.


## Implemented and verified

Declared the source-cut postphase's `gc` operation in its owning schema. Restored the existing operation guard at the command entry so CAS status and collection never run the ledger-only parser. Added neutral CAS fixture coverage and an executable test with parser and retirement callbacks that fail if reached. A combined run passed all 89 CAS and source-cut product tests, including their independent Python oracles. The repository implementation promoted successfully.

The original managed CAS unreferenced dry run then completed. It reported zero reclaimable objects and bytes, and kept all 1,057 objects. No destructive CAS collection was run.
