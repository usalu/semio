# 💾️ Generated record codecs with round-trip laws

Deutsch: Erzeugte Datensatz-Codecs mit Rundreise-Gesetzen.

## Why this format first

The most recent save/load mismatch was the host-capacity grant record on 2026-11-28. A live gate process wrote grant rows with the statistics inline (`peakMegabytes`, `observations`, `deviationMegabytes`). Readers started 12 minutes later expected them in the `.stats` sidecar and refused the row. Admission stopped host-wide. See ticket 26/11/10 GET-NORM-PLUGIN-WORKING-END-TO-END `unreadable-growth-grant-2026-11-28.md` and wave-1127 `result-H110.md`.

Before this change, the record was written by five hand-coordinated writers:
- `writeGrantV1`
- the handover claim
- the park writer
- the heartbeat `publish`
- the stats writer

It was read by four hand-coordinated readers:
- `readGrants`
- `withGrantStatsV1`
- `isCurrentFormatHostGrantV1`
- seven raw `readJson(grantPath(…))` plus `isHostCapacityV1("Grant")` checks in the gate and the upgrade. These ignored the format identity entirely.

The suffixes, the write order and the format version were repeated as literals across those places.

## What exists now

### Generic, domain-neutral: `🧰️framework/🔨️modules/🧬️schema/💾️persistence/` (live)

- **`🧬️schema/🔣️.json`** is the schema of a *persisted record declaration*. It declares:
  - the folder and the key pattern
  - the index part
  - the format identity (part, field, version, fingerprint)
  - the parts, each with suffix, definition, `required|optional` and `versioned`
  - bilingual messages
- **`🟦️.ts`** holds the declaration check, the `$ref` closure, the fingerprint and the generator.
  - The declaration check refuses repeated names or suffixes, a format part written after the index, an optional index, missing definitions, a non-integer format field and unanchored keys.
  - The fingerprint is SHA-256 of the canonical JSON of the versioned closure, with descriptions left out. It is identical to the H110 fingerprint `019f92fa…`, so the guard carried over unchanged.
  - The generator `generatePersistedRecordCodecV1` emits one module per record. That module contains:
    - TS types for every reached definition
    - a layout constant
    - paths and a key parser
    - a whole-record writer: parts in declared order, every part validated before anything is written, the format identity written by the codec itself
    - one writer per rewritable part
    - a reader: current or foreign (with index value and format)
    - removal in reverse order
- **`🏭️generate/🟦️.ts`** is the CLI: `repo tools exec --light bun -- 🧰️framework/🔨️modules/🧬️schema/💾️persistence/🏭️generate/🟦️.ts <schema.json> <Definition> <codec.ts> [--check]`. It also exports the freshness check `requireFreshPersistedRecordCodecV1`, which throws a bilingual `stale` error naming the regeneration command.
- **`🧪️testing/⚖️round-trip/🟦️.ts`** holds the generic round-trip law. It checks:
  - every file holds exactly what was saved
  - save → load → equal
  - each part rewritten alone keeps the record equal
  - a missing format identity gives foreign/unversioned
  - another format gives foreign with that format
  - an index value with an undeclared field (the incident shape) gives foreign
  - the writer refuses an undeclared field
  - removal leaves no file
  - coverage: every declared property is saved by some sample, and an optional part is left out by some sample
- **`🧪️tests/`** has 9 tests, run in 0.4 s:
  - the fixture `🧫️fixtures/🔣️.json` is a neutral `lease` record with refusal cases and on-disk verdicts
  - an independent Python oracle (`🐍️oracle/🐍️.py`) derives closure, fingerprint, order, paths, keys and verdicts
  - Ajv (third-party) judges every file
  - the in-repo validator is cross-checked against Ajv on every file
  - a negative test proves the law fails for a reader that drops a field, a writer that skips the format identity, and samples that leave a field unsaved

### The grant record (staged: `stage-grant-record/`, `repo land check` green)

- **Schema `🌡️host-capacity/🧬️schema/🔣️.json`**:
  - New `GrantRecord` declaration: `format` (GrantFormat, versioned) → `row` (Grant, versioned, index) → `stats` (GrantStats, optional, unversioned).
  - `Protocol.grantFormat` and `Protocol.formatSuffix` are deleted. The version and the suffixes live only in the declaration.
- **`💾️grant-record/🤖️generated/🟦️.ts`** is generated, checked in as source (a `.gitignore` exception, because the gate runs without a build step).
- **Writers moved onto the codec:**
  - `writeGrantV1` → `writeGrantRecordV1`
  - handover claim → `writeGrantRecordV1`, keeping the previous owner's stats
  - park and heartbeat `publish` → `writeGrantRecordRowV1`, validated on every write
  - stats → `writeGrantRecordStatsV1`
  - cleanup and stale reclaim → `removeGrantRecordV1`
- **Readers moved onto the codec:**
  - `readGrants` uses `readGrantRecordV1`. Files whose name is outside the key pattern are no longer grant records.
  - The seven raw row reads in the gate and the upgrade use `readCurrentHostGrantRowV1`, so they now honour the format identity.
  - `hostGrantFormatV1`, `isCurrentFormatHostGrantV1` and `withGrantStatsV1` are deleted.
- **Tests:**
  - New `🧪️tests/🔁️round-trip` (5 tests, 0.6 s) covers: codec freshness, fingerprint, the round-trip law over three samples that cover every `Grant`/`GrantStats` field, Ajv on every written file, and a grant held by the real gate reading back current.
  - `🪤️foreign-row` now classifies through the generated reader. Its fingerprint test moved into the round-trip law, and its fixture `fingerprints` field was removed.

## What a mismatch looks like now

| Change | Fails | In |
|---|---|---|
| Field added to `Grant`, `Handover` or `Phase` without raising the version | generation refuses (`fingerprint`), round-trip fingerprint test | ~1 s |
| Declaration edited, codec not regenerated | round-trip freshness test (`stale` names the command) | ~1 s |
| Writer puts a field the schema does not declare into the row (the incident) | writer refuses at write time; the law's "undeclared field" checks | at once |
| New field in the schema that no sample saves | law coverage line `no sample saves row.<field>` | ~1 s |
| Reader and writer disagree on suffix, order or version | impossible: both come from one generated module | — |

## Verification

- Generic module: `repo test-file 🧰️framework/🔨️modules/🧬️schema/💾️persistence/🧪️tests/🟦️.ts`: 9 pass.
- `repo land check stage-grant-record`: every gate passed:
  - typecheck: 71 files, 63 importers
  - declared tests: round-trip 5/5, host-capacity 30/30, foreign-row 4/4
- Wider host-capacity suite, overlay against live: see the next section.

### Wider host-capacity suite, overlay vs live (load 60-120)

I ran 32 test files one bun process each in the land overlay and in the live tree (`🐚️host-capacity-suite.sh`).

- Equal or better in the overlay for every file except two.
  - `🚪️gate`: 34/0 in the overlay, against 30 passed with 3 failing expectations live.
  - `🪤️foreign-row`: 4 in the overlay against 5 live, because its fingerprint test moved into `🔁️round-trip`.
- The two exceptions failed once in the overlay: `🔼️upgrade/🚪️gate` (1 fail) and `🤫️quiet` (2 fail; it fails 1 live). Both passed twice on a rerun at lower load (11/11 and 5/5), so they are load-timing flakes.
- `🦀️cargo-grant` fails 2 tests in both trees for the same reason: Python lacks `tomllib`. That is unrelated.

## Landing state (04:20)

- The changeset is **staged, not live**.
- `repo land check` was green, but the landing pre-check twice failed on a peer's type error in a file this changeset does not touch. That error is also in the live tree: `🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts:248` (TS2345, edited 03:37). It counts because that file imports host-capacity.
- Land it with `repo land --rebase --lane record-codec --wave "Wave 1127" stage-grant-record` once that is fixed.
- The landing is handed to the fleet coordinator's train.

## Rebase and handover (18:16)

- The peer error was fixed live at 13:03 (H125). The stage is rebased onto four drifted bases: a peer added `Grant.wantedMegabytes` without raising the format.
- The stage therefore raises `GrantRecord.format.version` to 2 (fingerprint `b3e3f7ec…`) and regenerates the codec.
- It also covers the new field in the round-trip samples, shifts the `🪤️foreign-row` fixture (adding an `older` row) and stages five tests that hard-coded format 1.
- The overlay checks are in the handover file.
- `🐚️host-capacity-suite-absolute.sh` runs the suite on a root that is not a checkout. That root needs full clones of `📦️packages` and `🛍️products`: symlinks load two instances of modules and break the gate's wait-marker tests.
- Handed to landing train H129 through fleet ticket `wave-1127/handover-grant-codec.md`.

## Next format: the host-capacity waiter row (planned 20:40, not staged)

- Format: `waiters/<arrivedAt>-<id>.json`, schema `Waiter`.
  - Hand-written writers: the gate's `writeJson(waiterPath,…)` (2 places) and the upgrade's queue writer.
  - Reader: `readWaiters`.
- It has no format identity. A reader that cannot validate a row reclaims it once it is stale, so an older process deletes the waiter rows of a newer one: the grant incident's shape, aimed at the queue.
- Plan:
  - a `WaiterRecord` declaration (format → row), generated with `🧬️schema/💾️persistence/🏭️generate`;
  - `readWaiters` classifies foreign rows and keeps them counted, never reclaiming a row whose owner is alive;
  - a round-trip law test.
- It touches the same five files as `stage-grant-record` (gate, status, upgrade, decision, schema), so it must be staged on top of that stage, after it lands, not beside it.
