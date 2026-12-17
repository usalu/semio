# Cargo lock replica recovery

The mutable workspace lock owner now retries one preserving workspace resolution and locked offline probe when the first successful resolution is followed by a stale-lock diagnostic. Both attempts remain under the same per-workspace lease. A second stale probe is refused. Immutable mode and non-stale or interrupted verification failures retain their prior refusal behavior; existing offline/online resolution rules are shared by both attempts.

The language-neutral recovery corpus and its JSON schema cover successful recovery, persistent staleness, other errors, cancellation, immutable mode and the ordinary path. The existing TypeScript port test uses Ajv for the schema and SQLite for an independent recovery-count oracle. The witness failed on the original code in `20261216T211019595Z-43061-urw91e` and passed in `20261216T211048081Z-45273-thurq0` (one test, 59 assertions). Existing refusal, missing-path and current-lock no-op cases passed in `20261216T211105536Z-46636-tbo7fi` (three tests, 150 assertions). No workspace lock or Procedural source was changed, and no native build was launched.

The complete local Cargo lock-owner Bun test file passed in `20261216T211126981Z-48332-tw0rx6`: 18 tests, 396 assertions. It exercises real Cargo lock resolution in isolated temporary workspaces, including the network-granted refusal case.

Changed files under `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/` are the production `🟦️.ts`, existing `🧪️tests/🟦️.ts`, and new `🧪️tests/🧫️fixtures/recovery.json` and `recovery.schema.json`, plus this ticket report.
