# Lane IN3: repo-mcp:install (wave 12/11 midday)

## Flight 33
- Started 12:55 (`repo run repo-mcp:install`, pid 11686), cut sha256:83df87b1f6f3 (199123 files, 55 s). Output `🗑️generated/in3/flight33.txt`.
- Status 13:19: compiling (neutral build child), no error yet.
- Flight 33 (cut 83df87b1f6f3, 12:55-13:35) failed: `semio-framework-replica-tiers` E0428 `fallback_code` defined twice (🎣️tiers/🦀️.rs lines 398/406, two peer additions). Fixed by removing the older env-reading copy (kept `fallback_code_of` + wrapper).
- Flight 34 (13:37-13:56, pid 93333) landed generation b4ba05a21375, green published, graph service did not auto-start (non-fatal). Directed restart seq 13: restarted, daemon pid 44606 (phase git:stage-priority at 13:56). `repo fleet status` answers (0 ready, 4 working at 13:56; worker faults unchanged, not install related).
- Verified 14:00: daemon pid 47441 phase run (beat.json, source worktree). Duplicate boot loop noted in coordination.
- Flight 35 (14:00-15:01, pid 51548, cut ffbe27f1b2f7) landed generation 705c1ade71a8, green published. Slow only through cargo-growth memory waits (spare under 1 GB), not a graph wait. Directed restart seq 14 restarted; daemon pid 2122 phase run 15:02. Fleet status: 0 ready, 6 working, 5 silent, 7 offline (worker faults not install related).
- Flight 36 (15:05-15:21) failed: capacity-decision E0425 light_lane::lend_lane undefined (peer half-edit); re-flown as 37 after the author defined it.
- Flight 37 (15:24-15:35) failed E0432 (decision lost eta/job_tokens/reclaim from a stale-copy write at 15:01); restored from HEAD; flight 38 started 15:37.
- Flight 38 (15:37-15:45) failed E0425 queue::ramp_slots; restored ramp_slots+call; a queued cargo check starved 15 min (cancelled); flight 39 started 16:03.
- Flight 41 (16:43-17:29) landed e62df9bc243e; restart seq 15. Fixes made: retry_when_full fallible collect + texts, persist Loaded.recovered stub (None), decision eta/job_tokens/reclaim/ramp_slots restores.
- Flight 42 (17:30-18:05) landed 3cbc7fea0199, graph service started by the install; restart seq 16, daemon pid 81690 run.

## Summary (12/11 12:55-18:11)
Done: flights 34, 35, 41, 42 landed (b4ba05a21375, 705c1ade71a8, e62df9bc243e, 3cbc7fea0199; green published each); directed restarts seq 13-16 all restarted, daemon pid 81690 in phase run at 18:06; graph service now started by the install itself (GV2). WSP verified: `repo cargo -- check -p semio-ui-contract-builder --tests` Finished in 1m55s. Failed flights: 33 (tiers fallback_code duplicate), 36 (lend_lane undefined), 37 (decision lost eta/job_tokens/reclaim), 38 (queue::ramp_slots), 39 (engine persist::Loaded.recovered), 40 (retry_when_full signature).
Peer-break fixes of mine: removed duplicate fallback_code; restored decision mods/reclaim/ramp_slots from HEAD (other hunks of the 15:01 stale write remain reverted vs HEAD: owner to check); `Loaded.recovered: Option<String>` always None (checkpoint-fallback detection NOT implemented); retry_when_full takes a fallible collect (Err ends retries), texts retryVolumeShort/Unknown en+de, image-shards test adapted (not run).
Not done: no flight for requests posted after ~17:30 (none were pending at 18:11); image-shards, engine and decision tests not run by me; duplicate boot loop (second entry exits 75 with "Another replica daemon already runs") not fixed; fleet status 18:11: 0 ready, 5 working, 6 silent, 7 offline (worker faults not install related).
