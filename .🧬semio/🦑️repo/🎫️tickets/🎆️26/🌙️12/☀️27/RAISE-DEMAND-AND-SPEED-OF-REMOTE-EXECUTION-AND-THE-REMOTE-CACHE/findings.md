# 🧭️ Findings of the area remote cache and remote execution (27 December)

## Start of the index (measured in `build-cache.log`)

- A restart takes 3 min 13 s (01:23:44Z to 01:26:57Z) and 2 min 4 s (02:33:35Z to 02:35:39Z) at load 50. The successor listens before the old process leaves, so clients keep a server.
- The snapshot of the index is 415 MB for about 431,000 entries.
- The part that takes up to hours is the full scan after the start. It runs when the last one is older than one hour. 5a8 changes that to one day. Measure again after 5a8.
- No collection finished since 26 December 21:05 (`status.json`, `ledger.json`, `evictions.jsonl` unchanged at 27 December 04:52). 5a8 gives each collection 300 s.

## Units refused as "not portable" (7 h up to 04:43)

- 710 refusals because the mutation derive reads workspace files that no compile has recorded yet, 675 crates. 607 came from one build lane; 54 crates had an event more than 10 min earlier. So it is mostly paid once per new crate and profile.
- Possible fix: predict the reads (authority projection, schema index shard, leaf descriptor, schema documents) instead of waiting for a recorded compile. Not started: it only helps the first build after new crates appear.
- 39 further refusals: build scripts and `SEMIO_BUILD_MODE`.

## A second kind of 401: the same signed request sent twice (05:21 CET)

- Case: run `20261227T042100263Z-35039-kjelfs` on the hub (from lean-builds). Its first upload was accepted; a second one, started 9 s into the run, ended with HTTP 401 at 60 s. The text is the server's own, not the client's stored refusal.
- Measured at 05:23: the server counted 135 refusals without a signature and 5 as `replay` since its start.
- Read from the code: `fleetSignedFetchV1` signs once and hands the request to the keep-alive pool. The pool sends a request again when a reused connection was closed. The second copy carries the same one-time number, so a server that already saw the first copy refuses it as a replay.
- Not proven: that this run was one of the 5. The server does not log which request it refused.
- Fix (not built): sign every attempt anew. No change of the check itself.
- The 135 unsigned requests are another matter; `cache-auth-stage` logs their sender.
