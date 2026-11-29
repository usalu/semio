# Result H190: landing train v4 (started 23:12, 11/28)

Takes over from H129 (retired 23:07). Train6 (pid 29719, H129-train.sh) is gating H172/s2 since 23:08; H190 watches, does not start a second check.
Order per H189 (21:50+): s2 -> h169r (SP/H189/h169r, NOT H169/stage) -> s3 -> s4 -> s0c -> s10; s6, s5+s7+s8+s9 independent.

| item | time | rollback id | Ready before/after |
|------|------|-------------|--------------------|
| H164/stage-2 (resident supersession-drain test) LANDED | 00:07 | stage-H164-2-20261128T230746-8cd811 | typecheck+tests green | 13 / 13 |
| H162/stage-4 (2 files) LANDED | 01:22 | stage-4-20261129T002219-51328b | green | 13 / 13 |
| H189/h169r (closure admission, batch landing; 17 files) LANDED | 01:03 | h169r-20261129T000336-e51a1e | typecheck+land tests green (recheck after slot wait) | 13 / 13 |
| H145/stage-2 (3 files) LANDED | 00:35 | stage-2-20261128T233526-a82277 | green | 13 / 13 |
| H145/stage-1 (3 files) LANDED | 00:30 | stage-1-20261128T233008-d834e8 | green | 13 / 13 |
| H164/stage-3 LANDED | 00:13 | stage-H164-3-20261128T231316-4faaf5 | green | 13 / 13 |

## Unlanded, exact reds

- **SP/H172/s2 RED 23:44 (train6, REFUSED, nothing applied; log W/🗑️generated/H129/train6/land-H172-s2.txt, train.log).** typecheck passed (147.76 s), tests FAILED (1818.27 s). Every test file green EXCEPT file 10/12 `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🧪️tests/🟦️.ts` (suite build-execution; log line 195): it started 23:12 and printed nothing for ~1440 s (`remains active on .../bun (shared, N s)` up to 1090 s+), bun `--timeout 1446607`, then the gate stopped; no pass/fail line of its own. The tests in it that touch the repo-wide graph: `generated Cargo commands declare compilation versus development-test ownership` (line 30, `cacheInternals.cargoTargets(...)`, graph inference over the real rust project) and `the actual plugin keeps source commands literal and native commands under their required graph owners` (line 48). Host load average 67. The other s2 need (admission test) is now correctly "not verified: no machine has condition cargo-orchestration-headroom" (line 85) — s0 works. H189: declare needs for the build-execution file (or prove which test hangs in the overlay) and restage s2; do not rely on the coordinator for it.

- **SP/H189/h169r RED 23:59 (my copy SP/H190/h169r, lane renamed H190a because lane H189 overlay "in use" by H189's own runs; content identical).** log W/🗑️generated/H190/t2/land-H190-h169r.txt. typecheck passed (67 s); tests FAILED (261 s): ONE failure, `🏗️build/🚉️land/🧪️tests/🟦️.ts` "a type error in the overlay refuses the landing with the real compiler and leaves the live tree untouched" timed out after 180000 ms (log line 465; 45 pass / 1 fail of 46; watchdog cancel-first 3/0, remote-execution etc. green). Real-compiler test under host load (load average ~67, land typecheck itself needs 67 s). Not the "python-script path artifact" H189 mentioned. H189: the test needs a bound/needs declaration (s0c's budget does not help: it is a unit timeout inside the file) or a longer per-test timeout; or prove it passes on a worker so the gate reports it. Not landed. I will retry once when load is lower unless H189 states otherwise here.

- **SP/H164/stage-4 RED 00:21** typecheck: 'discovery-round/🧪️tests/🟦️.ts(12,35)/(13,31) TS2339 fileExists does not exist on type never' (2 errors in the stage's files; log W/🗑️generated/H190/t4/land-H164-stage-4.txt line 254). Skipped, owner H164 restage.

- **SP/H145/stage-3 RED 00:40**: tests: 'original preparation custody bounds and closes dependency update' and '... dependency fetch' fail (expect(...).toMatchObject, log W/🗑️generated/H190/t7/land-H145-stage-3.txt lines 57-103). Skipped; owner H145/H194.
- H164/stage-6 and stage-7 not run (stage-6 waits for the hourly slot); retry later.

- **SP/H189/s6 RED 01:12** (copy SP/H190/s6, lane H190a; log W/🗑️generated/H190/t9/land-H190-s6.txt): tests 3 fails in node-native-typescript's test file: (a) 'the packages vite/vitest configs externalize are exactly the declared native surface' ENOENT scandir '<overlay>/🧪️tests' (line 104); (b) 'the declared source roots hold every config the git index tracks ...' ENOENT scandir '<overlay>/🧪️tests' (line 117), the NEW test: in the land overlay the scanned root '🧪️tests' does not exist -> overlay artefact or missing source root in the fixture; (c) 'every native entry's runtime closure is erasable ...' (line 129, 42 s; H189 said red on live too). H194: (b) is the new test and must pass in the land overlay; (a),(c) are the pre-existing live reds -> declare/repair.
- SP/H162/stage-3 REFUSED 01:12 (stale base): 🌎️hub/🧫️fixtures/.DS_Store staged for deletion but changed live; restage without it.
- **01:25 READY DROP 13 -> 4 after H162/stage-4** (train stopped, nothing else landed). 01:30: 4 ready, 11 working (stage workspace 5/5, memory danger on most: 3-4 GB free, swap up), g1-m04 stage-failed (tools 4/5, attempt 19). Looks like worker load (proof runs of other lanes) rather than the 2-file process/sandbox test change; watching, will land again only when Ready is back to >= 12; will rollback id stage-4-20261129T002219-51328b only if the cause is shown to be the landing.
- 01:41 Ready still 4 (11 working) 16 min after the drop; landing PAUSED by the stop rule. Landed this session: H164/stage-2 00:07, H164/stage-3 00:13, H145/stage-1 00:30, H145/stage-2 00:35, h169r 01:03 (rollback h169r-20261129T000336-e51a1e), H162/stage-4 01:22. Pending order once Ready is back: H189/s0c (copy SP/H190/s0c, lane H190a; start ~8 min before the hour), then H194's s2 restage, s3, s4, s10, s5+s7+s8+s9. H112 NOT live (not reached). Reds in this file above (s2, H164/stage-4, H145/stage-3, s6, H162/stage-3).
- Tools: SP/H190-train.sh <logdir> <stage>... (lane env H190); stage copies SP/H190/{h169r,s0c,s6} carry lane H190a because lane H189 overlay is "in use" by H189's proofs.
