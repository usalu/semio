ready to land: /Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️28/GENERATED-RECORD-CODECS-WITH-ROUND-TRIP-LAWS-AND-A-FIRST-OPEN-SPEED-FLOOR/stage-grant-record

# 💾️ Handover: generated grant record codec (stage-grant-record)

Deutsch: Übergabe des erzeugten Grant-Datensatz-Codecs an den Landezug.

- Ticket: 26/11/28 GENERATED-RECORD-CODECS-WITH-ROUND-TRIP-LAWS-AND-A-FIRST-OPEN-SPEED-FLOOR (report `💾️generated-record-codecs.md`).
- Lane `record-codec`, slot-bound area (build/process).
- Command: `repo land --rebase --lane record-codec --wave "Wave 1127" <path above>`.
- Bases re-checked at 18:16 on 2026-11-28: 14 based files all equal live, plus 3 new files. Not run here: `repo land check` (as asked).

## Rebased at 18:00 onto peer edits

Four bases had drifted. They were merged three-way into the stage, and the bases now equal the live hashes.
- `.gitignore`: a peer added `/units/` and `🧪️purity-*`.
- `🌡️host-capacity/🧬️schema/🔣️.json`, `🎫️gate/🟦️.ts`, `📏️decision/🟦️.ts`: a peer's graph-plan booking added `Grant.wantedMegabytes`.
  - The only conflict was the `HostGrantV1` docstring and type line in `decision`. I kept both sides.

`wantedMegabytes` changed the versioned `Grant` definition without raising the format version. Today's live guard (`🪤️foreign-row` fingerprint test) fails on that. The stage therefore does what the codec demands:
- **`GrantRecord.format.version` goes 1 → 2, fingerprint `b3e3f7ec…c0c5`**.
  - The TS generator and the independent Python oracle agree on it.
- The codec is regenerated.
- The `🔁️round-trip` every-field sample now saves `wantedMegabytes`, which the coverage law requires.
- The `🪤️foreign-row` fixture is shifted to current 2, with a new `older` row for format 1. Those are the rows live gates hold at the moment of landing; they stay counted with their declared megabytes until their owner ends.
- Five live tests that hard-coded `{"format":1}` or `toBe(1)` are now staged and read `grantRecordV1.version`:
  - `🧾️grant-record`
  - `🚪️gate`
  - `🎚️elastic-reservation`
  - `🔼️upgrade/👥️agents`
  - `🧾️blockers`

## Expected gate

- Type check: no errors in the staged TS files. I ran `tsc` over the 14 staged `.ts` files, 38 host-capacity files in the program, in a copy-on-write overlay of `🧰️framework` with the stage applied.
- Declared tests in that overlay:
  - `🔁️round-trip` 5/5
  - `🪤️foreign-row` 4/4
  - `🧾️grant-record` 4/4
  - `📌️plan-booking` 3/3
  - `🚪️gate` 34/0 (live today: 33/1, a flaky waiter test)
- Wider host-capacity suite, 33 files, one bun per file, load 55-70:
  - All passed except `🦀️cargo-grant`, which fails 2 tests live too (Python without `tomllib`). Its 2 further failures in the overlay are only because the overlay root has no `rust-toolchain.toml`.
  - `🔼️upgrade/🚪️gate` and `🔐️ledger-update` failed once under load, then passed (11/11, 3/3) on rerun, as they do live.
- After landing, live gates still running the old code read the new v2 rows as a newer format. They count them with their declared megabytes and never refuse the ledger, which is the H110 isolation. Rows of format 1 are read the same way by the new code.
