# Persistent State Directory Identity

The Windows data-directory inode can exceed JavaScript's exact integer range. The data binding and transfer schemas now require canonical decimal strings; the production data observation, remount root, transferred directory, and live/existing data rechecks use bigint filesystem observations. Transaction-record identity comparisons use bigint stats as well. The data fixture models use the same production observations, and SQLite stores exact decimal identity text; an adjacent large-inode corpus case exercises distinct identities.

The managed State test-file passed 8 tests and 137 assertions. Its fixture runs actual directory and transaction code with a bounded metadata port; it does not exercise the separately versioned native backing-image receipt. That receipt and its state binding still use numeric device/inode fields and can independently reject large Windows identities. Managed transfer/remount tests and focused type checking are in progress.

Managed transfer/remount test-file routes were skipped as undeclared on this host. Running those two files through `repo tools exec bun -- test ./...` passed 9 tests and 168 assertions, including SQLite and Ajv. The focused `repo typecheck --local` was stopped after the rust image reported 0 B free below its 5 GiB hard watermark; no typecheck result is claimed.

Changed files under `🧰️framework/🔨️modules/🏃️process/💾️state`: `🧬️schema/🔣️.json`, `📂️data/🧬️schema/🔣️.json`, `📂️data/🧪️tests/🔣️.json`, `📂️data/🟦️.ts`, `📂️data/🤝️transfer/🟦️.ts`, `📂️data/🧪️tests/🟦️.ts`, `🧾️records/🟦️.ts`, `🟦️.ts`, `👁️existing/🟦️.ts`, `🧪️tests/🟦️.ts`, and `🧪️tests/🔬️remount.test.ts`.
