# Non-UI release-source import preflight

At 08:23 UTC the bounded TypeScript literal-import scan covered 439 authored TS/JS files under build caller, build scheduler and scheduler tooling, OS dev (including host ports and distribution), and the Remodel variant. Package mirrors, generated directories and node_modules were excluded. The scan found the following live missing relative imports:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️flow-task/🧪️tests/🟦️.test.ts:2` → `🔗️dependencies.json` in the same directory.
- The same test at line 8 → `🔣️.json` in the same directory.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🧪️tests/🟦️.ts:15` → `🧫️fixtures/artifact-source.json` in that test directory.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts:12` → `📦️pack/📥️source/🟦️.ts` (production import).

The lane receipt changed to `sha256:e27942f9fac4f05e43dd166da49db816a724cfb32471423fa445fe69f8bf9e39`; no comparison of it against the earlier requested `d9dd...` snapshot is claimed. This scan does not follow dynamically computed imports or package aliases, prove reachability, validate exports, or replace a build. Raw results are in `🗑️generated/28/non-ui-relative-imports.json`; the ticket script accepts explicit source roots.

The missing pack helper and its test fixture were not found in HEAD or checked retained lane/private source paths. Existing `📤️publication/📋️manifest/🟦️.ts` is the canonical physical marker reader and `📤️publication/📥️sources/🟦️.ts` owns scoped file descriptors and digest recheck. The current pack caller expects a returned `paths` and `recheck`, but packs with raw pathname reads between them; it does not hold a source lease or bind those reads to admitted digests. The optional `sourceArtifactOwner` had no other caller in the examined dev tree. An exact owned reader or equivalent bounded byte verification is required; a marker-only or stat-only substitute would not establish actual source custody.

## Resolution and verification

The pack source and its neutral fixture were restored. It uses the canonical artifact publication manifest reader and bounded source-set digest admission, checks the exact owner and physical inventory, binds actual packed page, ordinary-file and split-core bytes to captured hashes, and rechecks marker, inventory and digests before completion. The complete existing pack suite passes 18/18 using short ticket-owned `🗑️generated/p` while retaining the 256-character path law. The ticket-owned custody suite passes 6/6, including Ajv/JSDOM independent checks, transient source drift, symlink rejection, marker change and cancellation. The optional source owner is still not evidence of a separate receipt or lease.

A fresh 08:29 UTC scan after concurrent fixes covered 440 files in the same roots and found zero missing relative imports. The scan is not a build or export/type verification.
