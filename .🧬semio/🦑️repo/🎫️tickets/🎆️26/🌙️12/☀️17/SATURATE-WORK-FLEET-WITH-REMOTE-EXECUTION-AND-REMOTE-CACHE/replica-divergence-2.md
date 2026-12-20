# Replica divergence 2: workers hold older bytes of `gateway-tools/Cargo.toml` than the journal head (2026-12-19/20)

Follow-up of `replica-divergence.md` and `closure-digest-pin.md` section 7.

## 1. Why it was not caught or healed

Not a blind put, not a stale-put hold, not a missing restore round, and the healer was running. The journal is correct and every replica attestation is honest about what it measures. What differs is the bytes on the workers' disks.

Journal of `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧳️gateway-tools/📦️packages/🦀️rust/Cargo.toml` (read with `path-history.ts`, newest last):

- 12-17 17:21:05 g1-m14 puts `ae24cd6d` (3025 B, one added line: `semio-os-mcp-inference-hub = { path = ".../🌐️inference-hub/..." }`), base `0791e272`.
- 12-17 17:21:25 g1-m14 puts `0791e272` (2925 B) on base `ae24cd6d` as member of the change set `1797524479366-000000-g1-m14` (size 2, the other member is `🌉️mcp/💡️inference/🦀️.rs`). A normal, based put: the head of the plain fold, of the coordinator, of g1-m01/m06/m16/m18 (applied live, mtime 17:21:26).
- Nothing after that, no `reassert`, no blind put, no row of this path in the coordinator's `held-stale.jsonl` for that event. So `held-restore.json` (reassert and blind puts only) had nothing to answer, correctly.

The 13 workers that hold `ae24cd6d` (g1-m02, m03, m04, m07, m10, m11, m12, m13, m14, m15, m17, m20, m21; g1-m22 too) wrote it on 12-19, eleven of them between 10:47 and 11:22 UTC (file mtimes 1797677274 to 1797679372; m21 at 06:41, m22 at 14:44), i.e. in the morning window of the restarts, rebaselines and bulk folds already seen with `project.json`; g1-m14, the author of the revert, included. Their folds, cursors, `manifestDigest` (`6361ffda89a4a4c3` on 8 of them) and `sync` are right, because every one of these is derived from the journal (`manifestBasis: "journal"`), never from the disk. `manifestJudged` compares the set of paths. `manifestHeads` is a digest of the journal heads and was never equal across workers at all (every worker had its own value at unequal cursors), so the honest-sync check of the last round could not see a disk difference either. This class is invisible to every coordinator-side check that reads attestations: only the bytes on the worker's disk differ.

Why the worker's own check does not heal it: the rolling drift audit (`🔭️drift/🦀️.rs`, `drift_step`) is the only code that compares disk bytes with the head. Attested `driftAudit` of the 19 reporting workers: 12 show `checked: 23` with `running: true` and a `startedMs` up to 20 h old (m02, m03, m07, m08, m11, m12, m13, m16, m17, m18, m21, m22), that is the audit visits only the rows whose register row has the head's hlc and does not advance on these replicas (audit runs only while `drift_idle`: no queue, manifest settled, not receive-only, no proof). The five that advance (m01, m10, m14, m15, m20: 70 000 to 290 000 rows checked) walk the register in path order and had not reached the `🧰️framework` range (byte order, `🧰` is late) after 10 h; at 512 rows or 250 ms a slice and a cycle of an hour a full walk of 390 000 rows is days under load 40 to 70. I could not read the register of a worker (the gate reads `.cache` of nobody), so which of the two conditions held on each is not proven; both show in the attestation. This is left to the engine owners; the fix below does not depend on it.

## 2. Repair (done)

Supported authority republish, not a script writing into the journal:

1. `worker-disk-sweep.ts` read every `Cargo.toml`, `Cargo.lock`, `package.json`, `📋️project.json` the coordinator holds (10 091 files: tracked plus untracked and not ignored) through the read-only gate verb `read` from every worker and printed the differences (first run garbled paths at chunk borders of the child pipe, fixed with `setEncoding`, rerun).
2. Result on the healthy workers (m01, m02, m03, m06, m07, m10, m11, m12, m13, m14, m15, m16, m17, m20, m21): exactly three manifests and two locks differ from the coordinator, all six answered:
   - `gateway-tools/.../Cargo.toml` `ae24cd6d` on 12 to 13 workers (the reported one);
   - `🧊️wgpu/.../📄️raster-sources/.../Cargo.toml` `467f4f32` on 11 workers (head `a1eae204`, newest origin g1-m14);
   - `🏗️build/🧰️native-tools/.../Cargo.toml` `8679286e` on 13 workers (head `24cbf69e`, newest origin g1-m03);
   - two `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/*/Cargo.lock` on g1-m02 and the root `Cargo.lock` (the coordinator's changes every few minutes; workers follow, the sample differences are lag).
   g1-m04, g1-m05 (retired/stale checkout, 152 and 195 differences) and g1-m18, g1-m22 (lagging: 217 and 185) were not asked by the manual repair; the healer (below) now answers them within its bounds. g1-m08 and g1-m19 never answered the gate.
3. `worker-disk-repair.ts --apply` proved for each path that the coordinator's file is the content of the newest journal event of the path (a put), then wrote one request per path `{path, sha256: coordinator, base: stale content of a worker}` into the drop directory of the authority (`.cache/f/authority/1797721403375-972ec559.batch`). The daemon published them as ordinary puts with a newer hlc (g1-server 1797721404237, put `0791e272` on base `ae24cd6d`).
4. Verified with the gate verb `read` (`worker-disk-verify.ts`, and `repo fleet mesh call g1-m11 read --input '{"paths":[...]}'`): g1-m01, m03, m07, m10, m11, m12, m13, m14, m15, m16, m17, m20, m21 equal on all six paths (gateway-tools `Cargo.toml` is `0791e272e1be12150d59dc7378e516556613368d528fa6ff13e8099d904200c7`, 2925 B, on g1-m11 as well). g1-m02 still has 49 blobs to fetch (`queue.checkout 49`, `sync false`) and converges when its queue drains; g1-m06 differs only in the root `Cargo.lock`, which moved again on the coordinator.

## 3. Root cause fix: the coordinator sweeps worker disks

The journal vouches for heads, the attestation for folds; nothing outside the worker vouches for bytes. `🧷️sidecars/🚑️healer/🧹️disk-sweep/` (schema first, plain `.mjs`, runs in the healer of g1-server, no native rollout):

- Schema `🧬️schema/🔣️.json`: `Policy` (names `Cargo.toml`, `Cargo.lock`, `package.json`, `📋️project.json`; closed prefixes `.git/`, `.cache/`, closed parts `node_modules`, `target`; interval 5 min; window 1000 paths a round behind a cursor; 6 workers at once; `quietMilliseconds` 900 000; at most 3 answers per path in 24 h, 1 h apart; at most 200 requests a round and 1000 waiting), `Verdict` (10 values), `Case`, `WindowCase`, `SelectCase`, `Fixture`, `State`, `Messages` en/de; the healer schema `Action` gained `sweep-worker-disk`.
- `diskSweepRoundV1`: lists the manifests (`git ls-files` tracked plus untracked not ignored, cached 30 min, about 50 s under load), takes the window after the cursor (byte order of UTF-8, wraps at the end), reads it from every usable roster worker with `read` (200 paths per call, `rest` asked again, a refusal counts the worker as not answering), compares with the coordinator's disk and answers a difference with one authority request per path (`base` = the stale content of the first differing worker). The order of the workers rotates every round, a round cut by its deadline still advances when a worker answered.
- Verdict `republish` only when: the path is a named manifest, not ignored; the coordinator holds a regular file under the size bound; the worker file exists with other bytes; the coordinator's file is the content of the newest journal event of the path (so a pending local edit of the coordinator is never pushed); the worker's file was not written within 15 minutes (its own edit is never overwritten); fewer than 3 answers in 24 h, the last older than an hour. Everything else is `equal`, `excluded`, `ignored`, `no-coordinator`, `absent`, `unregistered`, `recent`, `exhausted`, `cooling`.
- Wired into the healer loop (`🟨️.mjs`, every `intervalMilliseconds`, audit rows `action: sweep-worker-disk` in the heal audit, round line in the sidecar log when something differs or a worker does not answer).
- Oracle `🧪️tests/🐍️oracle/🐍️.py` (standard library) generates and checks the fixture: 619 verdict, 126 window, 6 select vectors, 0 mismatches. Tests `🧪️tests/🟦️.ts`, 10 pass (795 expectations): fixture against schema and all vectors, rolling window visits every path once, git listing equals a directory walk (third-party check: `git init`/`add` in a temporary directory), `read` with `rest`, the real round (one request with the stale base, one for two workers with different stale contents, cool-down), the non-regressions (equal, young worker file, absent, coordinator not at the journal head, dry run, ignored, oversized), failing worker plus rolling cursor, concurrency and rotation. Healer tests 30 pass, held-release 14 pass, restore 17 pass (`repo test-file`).
- Live: the first round after the healer restart (old sequential version) read 2 500 paths of 13 workers, found 35 differences and wrote 18 requests (all g1-m04, the stale checkout) with 2 workers not answering; its deadline cut it before the cursor moved, which showed that a sequential read of 18 workers does not fit a round, hence the concurrency, rotation, window of 1 000 and the cursor rule above. The final version was loaded by a second restart of the `fleet-mesh` sidecar.

## 4. Not done, open

- Whether the stuck `driftAudit` (`checked 23`) is the engine's `drift_idle` gate or the register/manifest hlc filter is not proven; the attestation could carry the reason (idle verdict and cursor) so that the fleet report can flag a stalled audit. Native engine change, not made here.
- Rust twin and Python oracle for the sweep round exist only as the pure verdict/window/select vectors; the round itself (mesh calls, authority drop) is tested in TypeScript with ports.
- Coverage is the four named file kinds; other kinds are one entry in `Policy.names`.
- g1-m08 and g1-m19 do not answer the gate; their manifests were not read.
- Root `Cargo.lock` differs on lagging workers all the time; the sweep answers it only after the worker file is quiet and the coordinator's file is the newest journal head.

## 5. Files

- New: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🧹️disk-sweep/` (`🟨️.mjs`, `🧬️schema/🔣️.json`, `🧪️tests/🟦️.ts`, `🧪️tests/🐍️oracle/🐍️.py`, `🧪️tests/🧫️fixtures/🔣️.json`).
- Changed: `.../🚑️healer/🟨️.mjs` (round wiring), `.../🚑️healer/🧬️schema/🔣️.json` (`Action`).
- Ticket scripts: `path-history.ts`, `worker-disk-sweep.ts`, `worker-disk-repair.ts`, `worker-disk-verify.ts`, `promote-disk-sweep.sh`.
