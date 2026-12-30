# Stdio publication inputs

The release input failure was caused by the live declaration splitting one native catalog into 12 domain sources while 11 publication payloads and 11 factory receipt catalogs had not landed. The absent paths were missing regular files, not symlinks. The publication command consumes the payloads and is not their generator.

The missing payloads were created exclusively from the HEAD predecessor: declaration integrity pointers identify each row by the SHA-256 of its live protocol source. Their union contains exactly the original 35 codecs and one open target, with no duplicates, and original row order within each catalog. Plugin and package identities use the composition owner required by the strict builder. The main Markdown payload was verified against its predecessor projection.

The 11 factory catalogs were created exclusively from the HEAD monolithic receipt catalog. Their factory IDs match the authored per-owner payloads and declared composition roster. Their union exactly contains all 35 original receipts, with unchanged fields and original order; every protocol SHA and projected codec identity was checked. The existing main factory catalog matched its projection. Existing files were not overwritten.

Focused publication and receipt tests passed: 19 tests, 252 assertions, run `20261226T213728491Z-3542-scxuj1`. These exercise all owners, strict inventory and source validation, language-neutral schemas with Ajv, independent Node SHA-256, stale and cross-owner rejection. The full `repo:generator-inputs:release` and its PublicationPlan census were not rerun here.
