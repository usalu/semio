# Dead files of the image stack, for the delete lists (turn 20)

L = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, O = `L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening`. Found by searching for importers, `mod`/`#[path]` declarations and manifest entries. Nothing was deleted.

## Rust: no crate declares them
- `L/🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/{🌱️incremental,🏜️idle-targets}/`
- `L/🏃️process/🦀️cargo/🛤️native/🚰️gc-once/🖼️images/`
- `L/🏗️build/🩺️doctor/🔎️probes/💾️storage/{📏️cap,📜️journal,🕸️retirement,🗑️orphans}/`

With them: their rows in `🚪️removal-door/🧪️tests/🦀️native.json` (class `unbuilt`, from `native-removal-door.patch`).

## TypeScript: only tests (and each other) import them
- `L/🏗️build/🌡️host-capacity/🧹️disk-recovery/🖼️image-slack/`
- `O/♻️reset/🧭️volume/` (its only other reader is image-slack, for a type) and the recovery test in `O/♻️reset/🧪️tests/🟦️.ts`
- `O/♻️reset/🧰️maintenance/` and `O/🔄️refresh/` (maintenance is imported by refresh and tests; refresh by nothing), with `O/♻️reset/🧪️tests/{🎚️signal,🧳️dismantle}/`

Check before deleting: source inventories name some of these (`🔧️tools/🏗️bazel/🎬️scopes/🔣️.json`, `🔣️taxonomy.json`, `🔣️schema-catalog.json`, `📦️packages/🟦️typescript/📋️project.json`, the image lease reader allowlist).

## Tests that import exports which no longer exist
- `🤝️shared-worktree/🖼️fixed-images/🧪️tests/🟦️.ts`: `attachCasVolumeV1`
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🧪️tests/📏️volume/🟦️.ts`: one of its `🧹️disk-watermark` imports
- `L/🏗️build/🌡️host-capacity/🧹️disk-recovery/🖼️image-slack/🧪️tests/🟦️.ts` line 26: policy field `elastic`

## Added 23 December (found by the messages session, checked by the coordinator)

- `L/🏗️build/🩺️doctor/🔎️probes/💾️storage/{📈️grow,🧷️rebind,📏️need}/`: `💾️storage/🦀️.rs` declares only `identity` and `tests`; no other `mod` or `#[path]` leads to them.
- Rows to remove with them: `L/🏗️build/🧭️test-registration/🧪️tests/orphans.json` (rebind, need), `L/🏗️build/🧹️cache-gc/🚪️removal-door/🧪️tests/📋️listed.json` (grow). `⚡️caching/…/🏗️compiler/🍎️substrate/🌱️birth/🎛️owner.ts` also contains `/📈️grow/`: read whether it means this folder or its own.
