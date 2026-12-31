# Registry discovery test authority

Retained-session tests now obtain a real live process invocation and its issued resource control, keeping production ownership admission intact while retaining their isolated storage fixtures. The bootstrap test follows the live session stage dispatch into `ensurePlaygroundSessionV1` and checks its progress and reader/stager sequence. The independent diagnostic fixture is validated with the actual schema parser before comparison.

The full discovery suite passes 18 tests (155 assertions), including both retained session cases and bootstrap. The OS-configured TypeScript root check of the test file reports zero diagnostics. An initial wrapper run from the generated directory exposed an incorrect working-directory assumption in the harness; the final run used the actual workspace root.

## File

- [Discovery tests](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🧪️tests/🟦️.ts)
