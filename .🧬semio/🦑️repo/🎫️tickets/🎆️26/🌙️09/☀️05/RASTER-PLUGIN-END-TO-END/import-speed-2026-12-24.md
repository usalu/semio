# Slow image import (state 23:22: jpeg-runs and png-runs compile, metadata only, 126 crates; no test compiled or run, nothing timed)

**Unit.** "completed units" is one job step. The first profile showed the DCT cut at 4,096 work units (≈ 240 samples a step); raster-site and the CPU profile then showed that the framework around each step costs 96 %, and that a turn lends about 4,096 actions and 256 KiB of copy. So an action must be large.

**`jpeg-runs-on-l2n.patch`** — one action is a run of ≤ 32,768 work units (buffer set-up, entropy, DCT, colour); `advance_while` asks the step deadline between actions; import step budget 1<<24. No existing law changes (runs shrink to the work left). New laws: 1/6/12 MP within 4/12/24 turns under the browser grant; an expired deadline yields after one action.

**`png-runs-on-l2n.patch`** (needs the JPEG patch for the step budget) — inflate, CRC, pixel conversion and clearing as runs of ≤ 32 KiB, rows at most one per action; the ingress already passes a deadline. New law: 500², 1000², 12 MP within 4/6/24 turns.

**Why a 500×500 PNG takes so long:** about nine actions per pixel, not one (4 inflated bytes, the compressed bytes for CRC, 1 conversion). With runs about 1,100 actions for the file. The 700×700 colour operation raster-site timed at 40 s is a different path and not addressed.

**Edit JSON (by reading, not measured).** The pixels go through base64 text in canonical JSON. The writer chains fragments within a step until the copy grant is spent and bills produce and append, so a pass costs about 2.7 × the pixel bytes of copy: 64 MiB at 24 MB of pixels, 128 MiB at 48 MB, that is about 250 and 500 turns a pass at 256 KiB a turn. The number of passes (seal, identity, operation bytes) I have not counted. The lever is the per-turn copy budget (geometry); `wire-fragments-on-l2n.patch` (64 → 1024 bytes) only lowers the cost per byte.

**Also:** `asset-hash-chunk-on-l2n.patch` (32 → 256 KiB a step).
