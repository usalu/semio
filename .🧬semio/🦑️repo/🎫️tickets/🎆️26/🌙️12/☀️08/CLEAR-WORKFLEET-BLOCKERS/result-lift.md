# LIFT: canary lift of g1-m03, g1-m15 (13 Dec 2026, 10:30 to 11:05)

Daemon on all four workers and g1-server: 7b29135a7a5e (flight 72). Tools: `lift-check.py`, `lift-watch.py`, `audit-puts.py`, `sw-retire.ts <origin> undo`. Observation logs: `obs-m03-lift.log.txt`, `obs-m15-lift.log.txt`, `watch-m15-lift.log.txt` (one line per minute: files, expected, queue, sync, stage, server sync).

## Script fixes (lift-check.py, backup lift-check.py.bak1030)
- The cursor compare required equality with g1-server; it now flags only a worker that is BEHIND the server (segment, bytes) and ignores the worker's own origin (the server's copy of m15's own segment is ahead of m15's own cursor by a few hundred bytes at any time).
- g1-server attests `manifestExplained {extra:1}`, so its digest and heads digest can never equal a worker's (m01 and m03 differ from the server at equal rows; workers agree among themselves). With `manifestExplained` present the digest/heads equality is replaced by rows within 10 of the server. Everything else (journal basis, unappliable 0, files == expected, queue 0, sync true, code, boot, findings) is unchanged.
- `lift-watch.py` verified: `audit-puts.py` reads `segments/*.jsonl` rows with hlc/operation/path/sha256, the current format (it listed 1747 puts of m03 of the last 2 days). The watch retires again only on "OLD CONTENT AGAIN" or "DELETE"; it does not trip on "changed content" (see m15).

## g1-m03 (canary), LIFTED 10:32:42
- Pre-checks 10:32: lift-check all ok (code, manifest journal basis rows 352608 vs server 352611, files 896526 == expected, queue 0, sync true, publishCode 2, boot 37, findings none; disk 41.8 GiB, warden ok, refold peak 3.4 GiB).
- Observation 10:32:42 to 11:03 (30 min, then a second watch of 4 h was started): 0 puts, 0 deletes in the journal (`audit-puts.py g1-m03` since the lift: sent 0; its segment stays 860900 bytes), no historic revert, g1-server sync true in all 31 samples, server files 356061 -> 356332.
- Behaviour after the lift: sync false from 10:33, stage fleet/refresh-fold/pause cycling over 352490 proof rows, `files` and `expected` fall together (896529 -> 857045, about 1.4 k per minute, queue 0 to 1, unappliable 1 path with blob-missing `🧭️registry-follow/🟦️.ts`). That is the absorb of loose git objects held by packs (LFT-3b item 2), not published, not a delete. Not converged yet (sync false), so m03 has not proven that it publishes correctly when it finally does.
- Readiness (repo fleet status 11:01): g1-m03 stage workspace (5/5), attempt 0, record 11 min; it passed repo-mcp; "stale readiness beat" only.

## g1-m15, LIFTED 10:56:32, RETIRED AGAIN 11:00:45 (by hand, watch had reacted at 11:01:07)
- Pre-checks 10:56: all ok except "1 cursors differ" which was the self-cursor artefact fixed above; files 455292 == expected, queue 0, sync true, journal basis, rows 352608.
- Timeline: 10:56:33 to 10:59:36 one new path put per 45 s probe (1 total each probe, 98 new paths in all); 10:57 sync false, state-load; 10:58 stage pause 40281/352498; 10:59 attest basis none, expected None, files 455299 -> 365365 -> 103037 (11:00:17) -> 102545; 11:00:22 burst of 114 puts (98 new paths, 16 'changed content' on `.git/objects/21/..` and `22/..`: paths whose head (m02, 12/10) has another sha and size, e.g. 127 -> 132 bytes: same git object, other zlib bytes, or other file; base chain was correct).
- Verdict: register collapse of 77 percent with basis none right after the lift plus puts that replace the bytes of existing head paths is the shape of the m14 incident. No OLD CONTENT AGAIN and no delete was published, so the watch did not fire by itself; I retired it myself at 11:00:45. Impact: 16 loose-object paths of the shared head carry m15's bytes (git cat-file on g1-server still reads the sampled objects as valid trees; not hash-verified for all 16).
- Final state: retired true (hlc 1797156045431), files 102545, basis none, sync false.

## g1-m01, g1-m12
- NOT lifted. m01 passes lift-check (all ok), but m15 shows that the same daemon code collapses the register after a lift; the rollout stopped on the rule "re-retire at the first anomaly". m12: queue 11957, files 869846 of 871352: not eligible.

## Open for the coordinator
1. Why m15 drops its register 455k -> 103k and attests basis none (stage state-load 10:57, pause 40281/352498): look at m15's daemon (mesh `status` replicaPid, boot phase) before the next lift; m03 did the same shrink but slowly and with basis journal and no puts.
2. Decide whether m03 should stay lifted while sync is false (watch-m03b.log, 4 h, retires on any old content or delete). The loose objects 16 of m15 should be compared with their previous heads (paths in `watch-m15-lift.log.txt`).
3. `repo fleet status`: only m03 progressed past repo-mcp (stage workspace 5/5). m15 is back at repo-mcp (2/5, attempt 4).
