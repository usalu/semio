# Bitmap Mounted Brush Receiving

The original locked Bitmap editor mirror reported five mounted brush failures: three generic native receiving failures and two resident-frame close refusals. The native receiving trait for OriginalRetirementFailure did not expose its retained typed causes. A regression reproduced None for both primary and nested causes; the trait now forwards original cause and the owning native test passes.

An initial member-abort change was reverted after review: the existing owner requires an actual selected Work quote before initiating close, which the proposed turn did not establish. The subsequent warm Bitmap result therefore describes an exploratory build, not the current source.

The warm locked mounted rerun compiled both changes but still failed all five. Three now show the real allocation extent refusal, shared with the Bitmap history lane. Two progressed past the earlier resident-frame refusal to an original recovery-loan refusal. The allocation owner is investigating real per-allocation accounting; the five-case outcome is not yet a passing brush witness. See generated bitmap-brush-retry.log while the ticket is active.

A separate actual group-lane test then reproduced another concrete defect: a publication requiring original native close was refused before its selected receiving quote could reach the caller. The lane now forwards the exact copy, capacity, release, and depth demand; the same native test passed after failing first. The original Source still performs the close. This focused test does not establish that the Bitmap brushes now pass.

The actual-lane regression `group/🧪️tests/🦀️.rs` failed with `original Source close requires its selected escrow quote`, then passed after forwarding `receiving_close_demand`. The test uses a native-close publication that refuses ordinary quote selection and checks all four quoted axes. The original Source close route is unchanged. The two mounted loan failures have not yet been rerun against the complete allocation repair.

The strict Bitmap author flow uses changed seeds 4001 then 4002, resizes the fresh example to 64×64, solves, then pins the preview. It does not exercise a brush. Fresh examples start at seeds 7/19 and outputs 24×24/32×24, so their first seed and resize edits are not no-ops; their initial pin counts 0/1 differ from the 4096 solved cells. Duplicate or reused state can still trigger no-op behavior. Pin-preview suppresses an identical assignment before publishing an edit. See bitmap-browser-author-audit.md for limits.
