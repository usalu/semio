# Cargo.toml reset to Git HEAD: root cause and fix (2026-12-22)

## Culprit
The coordinator healer's disk sweep (`sweep-worker-disk`, runs on `g1-server`):
`🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🧹️disk-sweep/🟨️.mjs`, `diskSweepVerdictV1` / `diskSweepRoundV1`.
It reads every worker's `Cargo.toml`/`Cargo.lock`/`package.json`/`📋️project.json` and, when a worker's bytes differ from the coordinator's file (= journal head = Git HEAD content), the worker file is older than `quietMilliseconds` (15 min) and the path has fewer than 3 attempts in 24 h (1 h cool-down), writes an authority batch. `reassertAuthorityV1` then publishes the head content as a put with `base` = the worker's bytes, which every receiver whose file equals that base applies. A not-yet-published local edit (here held back by the publish gate) is indistinguishable from "stale bytes", so it is overwritten with HEAD content. The verdict never asked whether the worker's bytes were ever fleet content.

## Evidence
- Heal audit `/Volumes/semio-store/v1/fleet/heal/audit/g1-server-held.jsonl`: action `sweep-worker-disk`, peer `g1-m17`, path layout `Cargo.toml`, `from` c9396eeb (our local edit), `sha256` baec54f3 (= `git show HEAD:`), at 21 Dec 20:54:57, 21:57:55, 23:55:17 (three attempts, ~1 h cool-down, maximumAttempts 3). Same on 20 Dec 06:49, 07:58, 09:22.
- Resulting `g1-server` journal puts (segment 1492) at 21:57:57 and 23:55:18 (sets of 3 and 4 manifests), `base` = c9396eeb, content = HEAD; local `.cache/f/sets/ledger.jsonl` shows `set-applying` for exactly these ids; `unpublished-edits.jsonl` shows the local edit as `held-back` each time.
- c9396eeb never appears as a put anywhere in the journal, so it was a plain unpublished edit.
- The 00:16:12 pixels set (3 manifests) is the same mechanism.
- Not the cause: `repo dev playground --source-cut` (no write path to live Cargo.toml found in the cut code); the quarantine (one-shot, manual); heads healer (last request 20 Dec/21 Dec 16:24, other paths); snapshot adopt/bless (only lock files / explicit regenerate switches). The coincidence with playground runs is because the sweep fires every ~1 h per path after the 15 min quiet time.

## Status for the 00:47 re-run
The layout manifest path has used its 3 attempts in the 24 h window (state on the server), so it is not swept again until about 20:55 today even without the fix; other manifests with fewer attempts remain exposed until the fixed healer runs on `g1-server` (requires the server to pick up the new code).

## Fix
`diskSweepVerdictV1` gets a new input `older` and verdict `unproven`: the worker's bytes must equal the content of an earlier put of the path in the journal (older than the newest event), else nothing is republished. `diskSweepRoundV1` computes it from the already resolved history (`olderOf`). Schema (`Case`, `Verdict`, description), Python oracle and the language-agnostic fixture were updated and regenerated (1200 verdict vectors, 0 mismatches), plus a round test ("a worker file whose bytes the journal never held ... never overwritten, however often the sweep comes").
Test: `mcp__repo__test_file` on the disk-sweep `🧪️tests/🟦️.ts`: 11 pass, 0 fail.

## Open risk
A stale worker file whose older content was compacted out of the journal is no longer auto-repaired (left to the blocker report). The same class of problem exists in principle in the heads healer, which already requires `older`.

## Second wave, 22 Dec 00:16–02:17
Eight manifests no longer matched their sources: pixels `codecs`, `image`, `vp8l`, `vp8l-huffman`, `vp8l-entropy`, `vp8l-job`, layout `original-body` and the hub layout composition. File times and content fit the sweep; the server audit was not re-read for this wave.
- The six pixels manifests were restored to the cargo metadata recorded on 21 Dec 02:23, right after the split.
- `original-body` and the hub composition were not in that record; their missing edges were added from what the source imports.
- Three missing dev-dependencies in the layout workspace were added from the audit; their tests have not been compiled yet.
- `cargo check --target wasm32-wasip2` of `semio-hub-layout-component` then exits 0.

Tools kept here: `manifest-edge-audit.py` (source imports without a declared edge; also lists macro templates, so read its hits critically) and `manifest-metadata-diff.py` (recorded cargo metadata against manifests on disk).

## Third wave (03:15:53) and the lasting cause

- The sweep reset the `codecs`, `vp8l/job`, `vp8l/entropy` and `vp8l/huffman` manifests again, which gave the cycle `vp8l → huffman → vp8l` and stopped the 03:56 playground build in Cargo preparation. The four layout manifests that only gained an edge were reset too.
- `restore-layout-manifests.py` restores every edge the component needs. A second run changes nothing. Run it right before each build until the cause is gone.
- The resets can repeat because this machine publishes nothing: `attest.json` of `g1-m17` reads `publishGround: "basis"`, so the coordinator never sees these edits. See `HELD-BACK-EDITS-20261222.md` and blocker `g1-m17-315`.
- Two things end it: the fixed disk sweep running on `g1-server`, and a proven manifest basis on `g1-m17`. The second needs a replica daemon restart, which would publish every held path (381 at the last count) without a gate. That was not done here.
- Update: `g1-m17` has published again since 06:44 on 22 December, so the coordinator now sees these edits.
