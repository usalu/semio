# 🔎 Audit A43: Fresh Worker Pain (Wave 1206)

Scope: ticket markdown modified since 2026-12-04 12:00, outside T. About 1,586 files; keyword sweep (capacity, refused, hang, stall, lease, offload, 413/503/507, OOM, killed, exit 75, sealed, waited) plus complaint-phrase filter. Named tickets read in full where short. Compared against `worker-feedback-wave-14.md` (lanes FI1, AW1, FQ1, CM1, CM2, FF1, DG1, SH1, RE1, TU1, WD1).

Hours are estimates from the quoted evidence, not measurements.

## Blockers

| # | Blocker | Evidence (file:line, quote) | Hours lost (est.) | Covered / NEW |
|---|---|---|---|---|
| 1 | Final links and Cargo units wait for physical-memory grant, 40 min to 5 h per run | `GET-BIM-PLUGIN-WORKING-END-TO-END/bim-progress-and-development-speed.md:231` "Each attempt spent about 45 minutes waiting for its physical-memory grant" | 8–10 across cited runs (BIM 90 min, GIS 40 + 66 min, CAD 84 min, Process 5 h, SHARE typecheck >1 h, PROCEDURAL 35 min, UNIFY 22 + 13 min) | covered by CM1, CM2 |
| 2 | Managed release waits for previous graph service generation | `SOURCING-END-TO-END/sourcing-progress-and-build-speed-2026-12-02.md:529` "waited about 12 minutes for the same graph service" | 1–2 | covered by FI1 |
| 3 | Fresh Hub waits behind cache collector's exclusive Cargo-store image lease | `GIS-PLUGIN-END-TO-END/development-speed-december-03.md:192` "waited behind the cache collector's exclusive Cargo-store image lease" | ~1 | covered by DG1 |
| 4 | Disk-headroom maintenance: `cache gc` waits in the memory queue; headroom measured the wrong volume | `GET-NORM-PLUGIN-WORKING-END-TO-END/disk-headroom-and-maintenance-2026-12-05.md:26` "### (a) `repo cache gc` waited in the memory queue" | ~1 | covered by DG1 (maintenance admission), CM2 |
| 5 | Broker livelock: a unit waits with memory free | `SEMIO-MCP-WORKING-END-TO-END/🔎️broker-livelock.md:34` "waited 1385 s while the host had 7125 MB available" | ~0.5 | covered by CM2 |
| 6 | A run hangs with idle rustc (stuck unit offload) | `GET-BIM-PLUGIN-WORKING-END-TO-END/host-plumbing-dec4-fix.md:49` "a run once hung for 2 h with idle rustc" | 2 | covered by WD1 |
| 7 | Warden or memory pressure SIGKILLs live bless and editor runs | `GET-NORM-PLUGIN-WORKING-END-TO-END/en1992-editor-integration-fix-2026-12-04.md:9` "were SIGKILLed by the host memo[ry]" | ~1 | covered by CM2 ("pause instead of kill") |
| 8 | Graph-reader admission refusal arrives after 3.5 h and kills the MCP rebuild | `SEMIO-MCP-WORKING-END-TO-END/📈️progress-2026-12-05-afternoon.md:38` "killed the MCP rebuild after 3.5 h" | 3.5 | covered by FF1 (typed deadline), CM2 |
| 9 | Agents' own 120 s, 550 s and 1,800 s timeouts cancel waits and lose the queue position | `GET-NORM-PLUGIN-WORKING-END-TO-END/framework-product-layering-2026-12-05.md:48` "cancelled by my own 550 s timeout" | ~1 | covered by FF1 |
| 10 | Fleet offer waits 601 s without a claim, then falls back to local | `GET-BIM-PLUGIN-WORKING-END-TO-END/bim-progress-and-development-speed.md:138` "A fleet offer waited 601 seconds without a claim" | ~0.5 | covered by FQ1 (offer/claim typed outcome) |
| 11 | Central fleet store full: HTTP 507 on g1-server while local ready heartbeats | `GET-BIM-PLUGIN-WORKING-END-TO-END/fleet-cas-upload-diagnostic.md:3` "failed during upload at the content store with HTTP 507" | ~1 | covered by FQ1 (413/503/507 before upload), DG1 |
| 12 | Every edit-health gate costs 120 s before a test, typecheck or Cargo check (edit-health gate, not capacity) | `GET-NORM-PLUGIN-WORKING-END-TO-END/edit-health-scoped-gate-2026-12-04.md:36` "399 s wall, of which 174 s waiting for host capacity" and `UNIFY-THE-RUST-REPOSITORY-CONTROL-PLANE/go-test-file-edit-health-reach.md:3` "waited the full 120 seconds" | ~2 per day fleet-wide (estimate) | NEW (FF1 covers deadlines, not the edit-health gate's fixed wait; not named in wave 14) |
| 13 | Compile-health sidecar: 0 of 815 jobs done, 43 failed, `repo cargo` crashes in Bun inside source snapshot (`[eval]:256`); `repo cargo` cannot run with a snapshot root as cwd (`.cache/b/l` partition refusal) | `FLEET-TEST-TARGET-COMPILE-WATCH/summary.md:45` "0 jobs done, 43 failed. Every job ends with `repo cargo` crashing in Bun" (root cause line 55) | ~3–4 (round with no record, no crate list, no tickets) | NEW |
| 14 | Concurrent Cargo requests duplicate compiles because keys diverge by profile, workspace frame and features (366 crates, 860 extra keys) | `SHARE-WORK-BETWEEN-CONCURRENT-REPO-CARGO-REQUESTS/📓️report.md:10` "come from **key divergence**" (profile and frame share about 220 of 460 pairs) | ~1 per Rust test wave (estimate) | NEW (CM1 covers canonical invocation identity only; profile/frame policy and merge-group follow-up not covered) |
| 15 | Worker enrollment took about 5 h of manual steering: duplicate manual and automatic installers, preflight checks timed out at 15 s, consent proof overwritten by a second writer of `launcher.json`, tool setup killed at the 1,800 s quiet bound | `PROVISION-MAC-WORKER-G1-M17/enrollment.md:173` "three checks ... timed out at 15 seconds"; `:216` "1,800-second quiet bound"; `:276` "two atomically written documents with incompatible schemas" | ~5 | NEW (SH1 covers zero-touch launcher and `repo doctor`, not installer duplication, proof overwrite, or preflight timeouts) |
| 16 | Shared tree index paths rejected for length (11 paths, all under this T folder); violates the 256-char rule | `PROVISION-MAC-WORKER-G1-M17/enrollment.md:175` "11 shared index paths rejected for length" | ~1 | NEW |
| 17 | `repo fleet schedule` always answered "no fleet store" because the store gate was not settled | `FLEET-TEST-TARGET-COMPILE-WATCH/summary.md:11` "Before this it always answered \"no fleet store\"" (fixed in that ticket) | ~0.5 | NEW (fixed, but no regression guard in wave 14) |

## NEW items ranked by hours lost

1. Worker enrollment chain (row 15), about 5 h.
2. Compile-health sidecar dead on arrival (row 13), about 3–4 h.
3. Edit-health fixed wait on every command (row 12), about 2 h per day fleet-wide.
4. Profile and frame key divergence causing duplicate compiles (row 14), about 1 h per Rust wave.
5. Shared paths over length (row 16), about 1 h.
6. Fleet store gate never settled (row 17), about 0.5 h.

## Notes

- Rows 1–11 are the bulk of the lost hours and are already in wave 14. Row 1 alone accounts for more than 8 h across the cited runs.
- Evidence for rows 3, 4, 5, 6, 7 and 8 comes from tickets dated 12/03 to 12/05 that were touched after the 12/04 12:00 cut-off.
- The lane pattern in the wave-14 table for the SH1 launcher covers the symptom in row 15 but not the four causes listed there.
