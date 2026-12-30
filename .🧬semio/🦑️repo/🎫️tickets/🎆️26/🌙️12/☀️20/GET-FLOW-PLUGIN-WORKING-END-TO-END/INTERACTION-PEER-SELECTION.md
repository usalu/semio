# Interaction peer selection repair

The WASIP2 compiler reported missing `InteractionView::peers_selecting_matching`. The owner exposes `peers`, a BTreeMap of other peers, and its existing `peers_selecting` implementation selects each peer once by finding its first matching domain and testing that domain's selected ids. The render path additionally accepts a table cell pick whose parsed table and scope match the current key; replacing the call with exact-id `peers_selecting` would lose that behavior.

The caller now traverses the actual peer owner in actor order, applies the same first-domain selection rule and the existing `matches_presence_key` predicate, and merges selected and hovered marks as before. Existing Rust fixture assertions cover encoded table matches, wrong table, wrong cell, and absent table; these tests were not run in this repair.

The native-build Rust source closure reader resolved the complete instance-jobs root for browser and WASIP2 configurations: 18 source entries each, no missing entries, corrected source SHA-256 `df4428ffecc225b12f7db8f3a989c74548d0cc57cbd29845230147cd787f1a9d`. This validates source closure, not Rust compilation or runtime behavior. The coordinator owns the actual compiler retry.

Live g1-m20 peer comparison: its caller SHA-256 `2dd846a290719bbd30cfdd77458a4b55f27fc0ce6dcccdc1e4993cc06a73f4cf` differs from the corrected local file only in the contiguous selection/filter replacement; the rest of the file is identical.
