# Cache gc fails on the bazel pin repair (2026-12-09)

## Cause 1: bazel reports "-"
- `repo tools setup all` runs `runToolchainsSetupV1(..., excluded=["bazel"])`: bazel is owned by its backend installer (`prepareBazel`), the toolchain provisioner has no `bazel` branch.
- `repo cache gc` passed `excluded=[]` to the repair and `[]` to the registry verify, so the bazel row was selected, never provisioned, probed as absent ("-") and failed against pin 8.4.2.
- Probe pattern `^bazel (\d+\.\d+\.\d+)` and the pin record are correct; nothing was wrong with them.

## Cause 2: design flaw
Reclaim ran first, then the post-gc tool check covered the whole tool table and set exit code 1, which the host warden counted as failed/futile.

## Fix
- `cache-gc/tool-pins` schema: new `setupExcluded: ["bazel"]`, new bilingual `skipped` message.
- `verifyToolsAfterGcV1` always reports the skipped kinds (en / de) before checking.
- Command passes `setupExcluded` to both `runToolsVerifyV1` (new optional `excluded` parameter) and `runToolchainsSetupV1`.
- Bazel is deliberately not provisioned during gc (a ~60 MB download on a low-disk host).

## Tests
`cache-gc/tests/tool-pins`: 10 pass, 0 fail (new: bazel excluded and all other rows kept; a failed repair still reports skipped kinds and failure bilingually; intact test expects the skipped line).

## Verification
- `repo cache gc --area=source-snapshots` now exits 0, ends with "Tool registry and Cargo home are intact".
- `df -h /`: 18Gi free before and after. That area had nothing to reclaim ("Removed 0 entries, 0 B freed"), so no space was gained from this run; the defect fixed is the failing exit, so warden reclaims of other areas are no longer reported failed.
- `SEMIO_REPO_SEAL=promote repo fleet status`: sealed snapshot 2467074b35f6 (promoted).
- No native code changed: `repo-mcp:install` not needed.
