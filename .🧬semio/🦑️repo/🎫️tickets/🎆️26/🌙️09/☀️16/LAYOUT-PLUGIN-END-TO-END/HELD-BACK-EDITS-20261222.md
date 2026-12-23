# Why g1-m17 holds its edits back (2026-12-22)

> **Outdated since 06:44 on 22 December:** `g1-m17` publishes again (`publishGround: ok`, `manifestBasis: journal`). The text below describes the state before that.

## Result
Nothing was published. No route allowed for this task can publish from this machine while its replica daemon is in this state.

## Cause
The hold is not per file. The whole machine publishes nothing:

- `/Volumes/semio-store/v1/origins/g1-m17/attest.json`: `publishGround: "basis"`, `manifestBasis: "none"` (`sync: true`, so it looks healthy elsewhere). `g1-m04` is in the same state.
- `publish_pass` (`🔁️replica/🔄️engine-refresh/📮️publish/🦀️.rs`, line 144) returns an empty report when `publish_ground() != "ok"`. `watch_unpublished` (`👀️unpublished/🦀️.rs`) then logs every path as `held-back`.
- Last own journal event: 20 Dec 17:28 (`head.json`, segment 46).
- `basis none` means the manifest was not proven against the journals. The proof starts when the daemon opens its state. In the code, it is given up without any fault record when the newest snapshot is ahead of the cursors the daemon loaded (`⚙️engine/🧾️proof/🦀️.rs`, line 124), and nothing retries it in the running daemon. This fits (no `proof.tbl`, no fault record) but is read from the code, not observed.
- `repo replica status` does not show the reason.

## How to release it
There is no `repo replica` command for it. `repo land` only writes live files and leaves publishing to the daemon.
What would help is a restart of the daemon (`repo replica run --handover`, or the healer's directed restart from another machine). The task forbade restarting it, so this is the coordinator's or the developer's decision. Afterwards `attest.json` must show `publishGround: "ok"` and `head.json` must advance. If it stays `basis`, the proof has to be retried in code.

Before the restart: run `restore-layout-manifests.py`. A restart publishes every held path, not only the four areas, and without any land gate.

Risk at restart: the publish guards then judge each held file against the fleet head and may replace some with the head (bytes kept in `.cache/f/lost`). Check the manifests and `Cargo.lock` again afterwards.

## Comparison with the newest published versions
Method: newest snapshot plus all journal segments, read only (`published-heads.py`, `published-heads-classify.py`).

Of 160 paths that differ from Git HEAD (or from the published head) in the four areas, 159 differ from the newest published version:

| Class | Count |
| --- | --- |
| published version is the HEAD content (no newer work to merge) | 116 |
| never published (new files) | 40 |
| deleted here, published version is HEAD (`pixels/🦀️.rs`, `vp8l/🎞️job/♻️retire-one/🦀️.rs`) | 2 |
| newer published work | 1 |

Merged: `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🦀️.rs`. `g1-m14` published at 04:07 `.inferences([...])` -> `.snapshot_inference::<LayoutInference, _>(...)`. It is applied on top of our version, which keeps `.composition::<LayoutSnapshot>()`. Not compiled by me; see the gate result below.

Looked at, no merge needed:
- `pixels/📷️png/✍️encode/🎟️uri/📄️paged.rs`: the head is younger than our file but its content is HEAD; ours only adds `impl Utf8Text`.
- `layout/Cargo.lock`: generated; the head (03:54) is younger than ours and may replace it.

## Coordinator sweep
It is still active: at about 04:13 the hub layout composition `Cargo.toml` had been reset again (restored with the script), and at about 04:40 the pixels `image/📥️decode` and `vp8l` manifests (restored again). Until the fixed disk sweep runs on `g1-server` and this machine publishes, manifests can be reset.

## Held back in total
381 paths at the last count: 155 in the four areas, 226 elsewhere and left alone (`🧰️framework` 147, of which `💻️os` 63, `🦑️repo` 51, `🏃️process` 20, `🌱️value` 6, other 7; `.🧬semio` 72; `✏️s` outside layout 4; `🌎️hub` 1; root `Cargo.lock` 1; `📜️script.ts` 1).

The four areas are probably not self-contained: held `🌱️value`, `🗜️deflate` and `💻️os` changes may be needed by them. This was not verified.

## Gate run
`repo land verify` over the 158 existing changed files did not finish and proves nothing: comparing the bases took about 15 minutes, then it started building a first-time scratch overlay in `/Users/ueli/.l/3f08/warm-0` (216 MiB when cancelled). I cancelled it (exit 130) because that folder tree was off limits and memory was tight. No gate passed or refused; `land check` on a stage was not run. The `warm-0` folder is left in place.
No build or test of the merged file or the set was run.

## Evidence of non-publication
At 04:37 `attest.json` still read `publishGround: "basis"` and `head.json` was still the 20 Dec event.

## Files changed by this work
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🦀️.rs` (merge above)
- `🌎️hub/🧩️compositions/📏️layout/📦️packages/🦀️rust/Cargo.toml` (restored by the ticket script)
- `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/📦️packages/🦀️rust/Cargo.toml` and `.../📥️decode/🧬️vp8l/📦️packages/🦀️rust/Cargo.toml` (restored by the ticket script)
- `published-heads.py`, `published-heads-classify.py` (new)
- this report
- blocker report `g1-m17-315` (`.🧬semio/🦑️repo/🚧️blockers/`)
