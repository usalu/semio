# Test contract report: group g4-os-misc

Status: all cases migrated and edited to the contract; NONE verified by probe or `repo` test run. Every probe and
test-parity run stayed in `[capacity] waiting` (needs 2048 MB, host short by about 3 GB, swap crowded) for 30+ minutes
and produced no verdict. Probe logs: `🗑️generated/test-contract/g4-os-misc/probe-*.txt`.
The reactor `wake-and-command-page-poll` case was not touched.

| Case | Oracle | Adapters | Verified |
|---|---|---|---|
| cli test-verb-planning | no-oracle `repo-cli-owned-test-verb-planning` (existing) | rust, go | no |
| cli entrypoint | `repo-cli-entrypoint-sqlite` (bun:sqlite recursive SQL, new) | rust subject, ts oracle | no |
| cli workspace-entrypoint (new, split from entrypoint) | no-oracle `repo-cli-owned-workspace-entrypoint` | ts | no |
| pets terrain-walking | unchanged | unchanged | no (fixture URI trailing "." fixed) |
| os plugin-model generation-publication | no-oracle `os-plugin-model-generation-publication` | ts (legacy bun:test replaced) | no |
| os plugin-model generation-digest (new) | `os-plugin-model-noble-sha256` (@noble/hashes 2.4.0) | ts | no |
| os plugin contract file-budget | `os-plugin-model-jsonpatch` (python jsonpatch.JsonPointer 1.33) | ts subject, py oracle | no |
| presentation deck-rendering | `presentation-lxml-html5lib` | ts (jsdom), py | no |
| os list-delta stable-identity | `os-list-delta-jsonpatch` (jsonpatch 1.33) | rust, py | no |

## Changes
- test-verb-planning: stray public.rs and verdict.rs moved to `🎯️test-verb-selectors` and `📬️test-file-verdict`; the `#[path]` in repo-cli and the `[[test]]` path in Cargo.toml updated.
- entrypoint: shared vectors moved from `⌨️cli/🧫️fixtures/🚪️entrypoint` to `⌨️cli/🧪️tests/🧫️fixtures/🚪️entrypoint` (so `shared://` resolves), all references updated (dashboard catalog, door and native-bypass tests, launcher README and go tests, repo-cli rust modules). The legacy bun:test 🟦️.ts was replaced. `developer-client.json` moved to `🧫️fixtures/🏁️workspace-entrypoint`. Manifest and `🔒️dependencies.json` (bun:sqlite oracleIds, capabilities, users) updated.
- Two `🔒️dependencies.json` entries: `@noble/hashes` kinds narrowed to test-oracle with oracleIds; jsonpatch/lxml/html5lib gained oracle ids.
- Legacy files deleted: generation-publication bun:test, file-budget 🟦️.test.ts and 🐍️oracle.py, deck-rendering 🟦️.tsx, two list-delta unit tests, entrypoint legacy 🟦️.ts (copy kept in generated dir).

## Remaining risks (root cause: unverified, host capacity)
- entrypoint SQL oracle is a restatement of the route table written without execution; likely needs iteration against the vectors (workspace/domain/dashboard edge cases). The Rust subject imports `semio_framework_repo_cli::repo_cli::entrypoint::plan_native_entrypoint`; the crate path and the `plan.kind` Display are unchecked.
- workspace-entrypoint imports `rootCommandHelpV1` / `rootCommandRegistryV1` from an assumed registry path and project.json shapes (client/native targets); unchecked.
- list-delta Rust adapter never compiled (may need extra subjectHostPackages).
- deck-rendering: jsdom XPath function support and expected counts unverified.
- python jsonpatch oracle id rename (`os-plugin-model-jsonpatch`) is applied in manifest, feature, py and baseline.
