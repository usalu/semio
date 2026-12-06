# Raster Bake Copy Attribution

The 2026-12-05 00:39 native diagnostics report 1,789,554,225 copy bytes for flatten and 1,789,570,136 for merge against 528,482,304 issued bytes. The next undo rejects the previous event; the bake reached phase 41 before the refusal. The same run reports a transient PreflightingCommit block with zero current copy grant. It does not isolate a phase or prove duplicate accounting.

The two fixture-created blank pixel layers each have 512 × 512 extent. Their baked output has 1,048,576 RGBA bytes. Compositor zero fill and pixel commit each account approximately one output buffer, and the bake content hash scans it once. These visible charges do not alone explain 1.79 GB. The remaining candidates include downstream image representation and publication receipts; no stock increase or behavioral correction is justified without attribution.

Diagnostics gated by SEMIO_RUNTIME_DIAGNOSTICS now print cumulative retained progress at raster bake entry and completion, and fixture dispatch start, admission and settlement. Their deltas distinguish bake from mounted publication and cleanup in one fresh native run. No heavy build or test was started during this investigation.

## Canonical payload trace

Bake moves raw pixels into the Semio image frame and emits AddLayerAsset with an Arc-backed RasterImagePayload. Its canonical tree delegates to the Semio image snapshot, whose frame derives a tree with rgba8 as Vec<u8>. The generic Vec tree presents an array with one child per byte. The pack encoder also exposes an explicitly authored octet role, but the generic Vec implementation does not supply that role.

The Store canonical source drives semantic verification, identity and sealing owners. The sealer counts the canonical edit and traverses it again for hashing when its inline page cannot retain the full encoding. Native canonical tree traversal has a flat batch path and a fallback that binds and later retires an owning projection for each child; the fallback quote includes projection and binding headers. The batch path requires at least 32 bytes of both window and available copy grant. Thus byte-proportional scalar projections are a concrete possible cost, but the observed overdraw does not establish how frequently this fallback ran. The upcoming bake/dispatch progress readings are required before attributing the total or changing behavior.

Source: raster bake work phases 10 and 32; raster image-payload lines 9, 22–29, 102–105; stdio Semio image frame lines 42–51; framework pack canonical tree lines 7–11, 194–216, 238–241, 403–437, 651–669 and 715–760; replication canonical edit sealer lines 120–160 and 179–180.

The canonical tree already exposes `ArtifactCanonicalOctets`, which preserves the ordinary JSON array and exposes the same original byte backing to the encoder. It provides a possible local optimization for `SemioImageFrame.rgba8` if the publication trace confirms the byte traversal dominates. This does not require changing the image schema or the existing `ToValue` representation.

## Indexed operation wire

Raster installs the canonical operation wire, which uses the indexed ArtifactCanonicalJsonCursor, not the native tree cursor. A scalar JSON array originally advanced through separate push, scalar inspection, scalar output, pop and separator steps per octet. ArtifactOriginalOperationBytes adds 17 copy bytes of owner metadata on each advance, so these steps multiply actual wrapper receipts. An indexed array batch now serializes bounded runs of unsigned 0–255 values in their existing JSON array shape, charging formatting and output bytes; mixed arrays and small windows retain the scalar fallback. The neutral boundary-value fixture and a serde comparison exercise output equivalence and a turn bound.

This source trace proves a repeated per-octet cost but does not independently apportion the full measured 1.79 GB among publication owners. Both the indexed batch and the prior native-tree fallback require focused tests and a fresh mounted measurement before asserting that the event fits.


## Canonical octet arrays, 02:27 UTC

The retained native JSON tree test passed the serde comparison and copy ceiling with a narrow output buffer after increasing only the fixture’s final source-retirement allowance. A separate indexed Store JSON cursor batch now copies adjacent octet scalars in bounded groups with the same array representation. The tagged binary operation source can additionally publish image bytes as borrowed Pack octets. Full mounted verification is still needed to attribute the remaining copy budget.

## Focused cursor checks

The native tree octet-array regression passed after its test-owned source retirement was funded through the existing cold-source grant helper; its measured encoding budget remains independent of that close grant. The Store indexed-cursor production crate compiled, but the filtered regression did not run: the Store test companion has 124 unrelated compile errors, including removed RetireOwned retirement APIs in its borrowed-tree tests. The compiler reported no diagnostics at the newly added indexed test lines.

The indexed regression was moved to a direct test of the existing semio-os-store-canonical-json crate, avoiding the broken Store companion. The focused run passed: one test, zero failures, including serde parity, narrow output widths, grant receipts, and the 4,096-octet turn bound. A mounted publication measurement is still needed.


## 02:43 UTC framework results

The indexed Store cursor’s isolated serde and turn-budget test passed at output widths 1, 2, 7 and 64. The full retained JSON tree target passed all 29 tests. The broad Store companion still contains older retirement-custody fixture contracts, covered in the separate bin-09 audit. The measured Raster publication stock remains a mounted acceptance criterion.
