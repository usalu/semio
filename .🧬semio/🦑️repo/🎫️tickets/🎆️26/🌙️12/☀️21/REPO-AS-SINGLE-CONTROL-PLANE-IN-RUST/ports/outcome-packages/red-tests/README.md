# 🔴️ Red tests of round 7, 23 Dec

Order: `../P0-test-repairs.patch`, then 1 to 6. Patches 1, 2 and 3 each touch one test file. native-run compiled and ran them: 1 and 2 make `repo-cargo-generated-sources` green; with 3, 4 and 5, `repo-cargo-request` is green (16 of 16) and `semio-repo-build-profile` had 14 of 15; 6 makes the last one green. Patch 1's generator `exports_typescript_bindings` did not run: the `🧰️framework` workspace needs the crate `parry3d`, which is not in the offline store, and a download needs the user's yes. Patches 4 and 5 belong together; they apply to the live files of 23 Dec 05:28 and 4 parses. Patch 6 was compiled and run on 23 Dec: `semio-repo-build-profile` 15 of 15, `semio-framework-schema-validator` 14 of 14 (`../slot-2026-12-23.md`).

| Patch | Cause | Place, and why there |
|---|---|---|
| `1-projection.patch` | The test compiles the generated `🪪️manifest/🟦️.ts` in with `include_str!`; no contract names it as a consumer | **Test.** This test is the generator: `framework-rs:generate` runs it. As a declared consumer, the file would be rewritten before the test that compares it, so the comparison would prove nothing. It now reads the file when it runs, so nothing generated is needed to compile |
| `2-generated-sources.patch` | Our `ProcessRunner` in `P0-test-repairs` returned only stderr | **Test helper, our mistake.** The product's runner returns stdout, then stderr (`capture-text.rs`, `tail`); the product is right |
| `3-cargo-request.patch` | The profile policy now writes `--config=<setting>` as one word; this test still looked for `--config` and the setting as two | **Test.** The product changed on purpose and its own tests were changed with it; `workspace_owner` finds the owner correctly |

Were they green before? No recorded run was found, so this is read from the history:
- 1: the check looks only at crates listed in `📋️build-owners.json`, and this crate was added there on 20 Dec (`cb12bded8d0`). For this crate it could be green until then and has been red since.
- 2: in the last commit the product still had `ProcessRunner` with stdout before stderr, so the test compiled and matched. It broke with the uncommitted removal of that type.
- 3: it matched the product until the uncommitted change to `--config=<setting>`. It stopped compiling earlier, on 21 Dec, when a new test called `transaction_check` without importing it.

## Patches 4 and 5: the build profile (`semio-repo-build-profile`)

**`5-profile-vectors.patch`: the recorded cases were out of date.** They hold the answers of the TypeScript profile policy and dated from 20 Dec, before the policy changes of 22 Dec. They are recorded again from TypeScript, not from the Rust output. SHA-256 of the new file: `72f9f2c9573c2a950f5e92054aafe1e8b9dab79cb70690af678a8e828c723526`.

The original script `components-port-stage-2b-oracle.ts` (ticket `REPO-RUST-CONTROL-PLANE-END-TO-END`), changed only in where it writes, was run first and compared with the old file:

| Section | Difference |
|---|---|
| `renders` | 90 of 460 shared rows changed; 8 inputs replaced, because they are built from lists in the schema |
| `appends` | 12 changed: `--config=<setting>` as one word, limit 512 instead of 256, length counted with the prefix |
| `leans` | 2 inputs replaced, no answer changed |
| `ltos`, `compositionsOf`, `config`, `requestedProfiles`, `artifactArguments` | none |

`record-profile-vectors.ts` is that script with two additions: cases for the component linked with local optimization, and the selector limit read from the schema. There are now 492 rendered cases (316 with an answer, 176 refused); before, 468 (296 and 172).

**`4-profile.patch`: a real difference between Rust and TypeScript.** Since 22 Dec, TypeScript gives `semio-hub-remodel-component`, built alone as a prototype for `wasm32-wasip2` in the repository, `lto=false`. Rust did not know this rule; by reading, it gives `"thin"`. The old cases had no such input, so no test showed it. The patch adds the rule to Rust, a test on the shared `prototype-local.json`, and the new count 316. Patch 5 without 4 leaves the profile crate red.

Record again or compare, from the repository root:

```bash
node --experimental-transform-types --import "<this folder>/json-hook.mjs" "<this folder>/record-profile-vectors.ts" --check
```

Without `--check` it writes the live case file; `RECORD_OUT=<file>` writes elsewhere. `json-hook.mjs` only lets Node read JSON imports as Bun does.

After the package that converts the profile crate, its case file holds fault codes instead of the TypeScript sentences: record, then run `python3 -I fault-codes.py <case file>`. It stops at a sentence without a code. The copy already has patch 4 (with `Fault`) and the new cases in this form.

## Patch 6: unique lists in the schema validator (`semio-framework-schema-validator`)

**A fault in the product.** With `uniqueItems`, the Rust validator compared every pair and counted each comparison against its limit of 65,536 steps, so it refused every unique list above 362 items. TypeScript has no such limit. The new recorded case with 512 selectors shows it. A prototype build uses 257 selectors today; about 105 more would have been refused in Rust only.

`6-unique-items.patch` hashes each item and compares only items with the same hash, as TypeScript already does by key. Equal numbers (`1` and `1.0`, `0` and `-0.0`) and objects with another member order share a hash. The step limit stays; each item now counts as one step.

Shared cases: `🧪️tests/🧩️uniqueness/🔣️.json` (20, among them 400 and 5,000 items, each once all unique and once with one duplicate at the end). The TypeScript subset and Ajv pass all of them (run with `node`, 23 Dec). The Rust test also checks that the steps grow with the number of items.

Since 23 Dec the shared cases and their TypeScript test are in the tree, and the patch holds the Rust part only (three files). The same cases measure the process record validator: `../unique-items-process-records.patch` (not compiled; applies and is formatted), which removes its every-pair comparison and lets `1` equal `1.0` there too. To run with `semio-framework-agent-sessions`, the crate of the host capacity gate and `semio-framework-repo-mcp`, which include that file.

The TypeScript validator does not have the square cost. Measured with `node`, best of 5: 5,000 strings 1.4 ms, 80,000 strings 17.6 ms; 5,000 objects 2.4 ms, 80,000 objects 52.5 ms. It needs no change.

In Rust, hashing and the step count grow linearly; grouping equal hashes uses a sort (n log n). An extra step is counted only for two items with the same hash.

To run: `semio-framework-schema-validator`, `semio-framework-schema`, `semio-repo-build-profile`. The validator is a framework crate, so many crates build again after this patch.
