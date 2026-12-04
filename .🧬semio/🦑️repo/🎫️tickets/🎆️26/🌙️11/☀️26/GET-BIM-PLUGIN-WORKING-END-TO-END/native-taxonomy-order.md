# Native Taxonomy Ordering

The frozen native run failed on `assets-build` input pattern ordering. The live workspace root project metadata identifies `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json` as the authoritative taxonomy. The validator in `🔍️discovery/⚗️audit-generator-contracts/🟦️.ts` requires unique entries equal to a JavaScript default `.sort()` copy.

The live `assets-build` list already contains 10 unique entries in that order. A direct check using the exact predicate found no ordering or uniqueness failures among 39 generator contracts. No source changes were made.

The current `🔐️taxonomy-authority/🧪️tests/📋️manifest-order/🟦️.ts` exercises the full taxonomy validator and independently checks `framework-manifest` with SQLite, but specifically asserts that contract rather than `assets-build`. The current `🎯️generator-scope` test covers workspace authority. These tests were inspected, not run; the ordering predicate was checked directly against live JSON. A fresh native snapshot is required to verify the corrected live data in that pipeline.

## Fresh capture and relaunch

The managed source capture `8232fd730dc25f1d4891edcc9327ac313dc4591b6a2f3e8a9f4ecee08388f72d` contains 176,962 files with zero pending changes. I ran the real catalog validator inside the sealed source root. It passed and reported ten asset-build input patterns. Native desktop was relaunched from that validated root. The stdio manifest, lock and both test files also matched the live bytes at launch, so the two stdio targets were requeued against the same capture.

## Native startup after taxonomy validation

The normal launcher passed registry discovery and generated the playground inputs. Its runtime publication selected model generation `157c8f605a6932ca3474ce97`; the receipt binds WASM `384a04971e1bdcaecbcbce5d9b1f17eba10f30330fb97ae941ae51032e20b346` and source `0f8436dedd5b8b19c40f83b9c685df8af9b51324f9029d23662168690b8bc70d`. The held intrinsic value, job, and plugin source bytes differ from rows tied to that digest. The launcher checks the model head and files before copying the artifact group, but the model lacks the canonical source manifest and the launcher does not verify its freshness. The native run has therefore reached real staging with an earlier guest. A source-bound model publication and native reuse check are in progress. The normal React build also emits the shared model stage, so publishing both from one validated capture will avoid a duplicate guest compile.
