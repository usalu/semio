# Disabled native owner-keyed pane fence seam

The isolated overlay `🗑️generated/bim-pane-owned-fence-seam-stage/review.json` has SHA-256 `1f4619a1a4f43ec4e9674341035ae52949be0d647373917d22c85e9e7616d958`. Its transient registry preimage is the effective 257-path successor `bbe4ba8dcbe6ca66e41ac9a080b0dce5151bd6bc4788ff2adae13afc1b72e668`; the other three preimages come from frozen 1625.

The candidate carries forward the previously staged bounded, paid existing-partition fence, default-rejecting app trait and app implementation. A scheduler seam takes an already-held NativeCloseKey, compares its lifetime to the request, checks it against the current live key and exact cell allocation, takes the exclusive app lock, rechecks the key and calls the app fence. Pending and fenced remain distinct from a terminal applied receipt. No new pane partition is allocated by this fence.

The WIT dispatcher still rejects PanePollLifecycle before kernel lift, and the scheduler seam has a separate constant-false gate. It is not connected to authenticated event custody. The expected window id/kind must come from an independently owned exact scope, not from echoing untrusted payload fields; transition ordering, terminal publication settlement, native scheduling and compilation remain unproven. Ordinary hostEvent remains unauthenticated. Nothing here issues authority or enables the feature.

Tree-sitter checks the staged Rust source and SQLite vectors exercise the abstract deny cases; these are not native integration tests.

The Rust parser reports the same two pre-existing async-closure grammar errors in the frozen app implementation before and after this overlay; the other three staged files parse without errors. No native compile was run.
