ready to land: /Users/ueli/semio-wave-sp/1201/H407/stage — gate check pending (train). LAND ORDER: H412 (typefix), then H405, then H407 (the gate file 🎫️gate/🟦️.ts is staged on top of H405's staged copy; its base is H405's staged hash, so it is refused as stale until H405 has landed).

# H407: capacity wait-line spam (18 MB land logs)

## Root cause
`announcedForeign.add(id)` returns the Set (always truthy), so the "older format ... isolated instead of refused" line was written on every loop tick of every admission, not once. The wait line was written on every progress tick (5 s) with changing numbers.

## Change
- 🎫️gate/🟦️.ts: foreign grant rows announced once per process (module-level set keyed by gate directory + id, `has` then `add`). Waiting tick: `hostWaitNoticeV1` decides `full` (first tick, or reason / blockers / wait-limit change), `again` (short line "waiting Ns for X: reason, nothing changed since the last line", once per `Protocol.waitNoticeMilliseconds` = 60000, below the 120 s freshness window of the sidecar supervisor and matching its `^[capacity] waiting \d+` pattern), `none`. The typed progress event (`control.publish`, `onWait`) still goes out on every tick. Warden hold line uses the same rule.
- 📏️decision/🟦️.ts: pure `hostWaitNoticeV1`, `blockerKeyV1`, type `HostWaitNoticeStateV1`.
- 🧬️schema: `Protocol.waitNoticeMilliseconds`, message `waitingAgain` (en, de).
- land 🔬️gates/🟦️.ts `landTapWaitsV1`: the gate summary keeps the FIRST wait line of a wait (was overwritten by each later line).
- 🧪️tests/🟦️.ts: placeholder values of the refusal test gained `reason` (live red "notAdmittedAtOnce {reason}").

## Older-format grant row decision
Dead holder: already reclaimed by `readGrants` (reclaim path, test in 🪤️foreign-row). Live holder (e.g. pid 24443 of old code, 3584 MB declared): its reservation must stay counted while it lives (dropping it would overcommit), so the stand-in stays, announced once per process, silent afterwards. No new legacy path; no writer of the old format exists in code, the row disappears with its holder. Note: the live pid 24443 keeps that row until it ends.

## Tests (new)
- 🧪️tests/🪧️wait-notice/ (🟦️.ts, 🐍️.py oracle, 🧫️fixtures/🔣️.json): 11 table cases vs Python model; both languages of the short line; gate-level 2 simulated minutes (skewed clock): exactly 3 lines (full, full on reason+blocker change, short heartbeat), >= 20 progress events; foreign row announced once over 3 admissions in en and de, dead-holder row silent.
- land 🧪️tests/🪧️first-wait-line/🟦️.ts.

## Proven / not proven
- Ran on this machine inside two wrapped land checks (before the 02:15 no-land-check rule): all new tests and the host-capacity facets passed except one assertion that exposed the `Set.add` truthiness bug (the fix is in the stage but that single test was not re-run afterwards); land-tap test passed (68 pass for land suite incl. earlier edition); suite-law passed; limits/dangling imports passed.
- Typecheck of the check ran with H405+H412 files merged: remaining errors were only unrelated/stale (H412's warden finalLinks, a stale copy of the land gates file I have since re-checked-out and re-edited). The final stage was NOT typechecked and the foreign-once test NOT re-run: train gate checks it.
- H405's leaked-images test failed once on `<140 ms` timing under load 50 (not mine).
