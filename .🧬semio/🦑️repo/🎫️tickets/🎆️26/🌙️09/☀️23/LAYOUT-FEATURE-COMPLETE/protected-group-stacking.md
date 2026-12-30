# Stacking groups with protected frames

Bring to Front, Bring Forward, Send Backward and Send to Back previously filtered locked and hidden frames individually. If a selected group contained a protected member, another member could cross intervening artwork while the protected member stayed behind.

Stacking now excludes the selected group as a unit when it contains a locked or hidden selected member. Other selected units can still move. An explicitly entered group still permits stacking an eligible member inside it. The command keeps its existing stack-order mutations and returns the existing skipped-selection notice when protection applies.

The [language-neutral fixture](/Users/ueli/Documents/semio/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🗂️order-selection/🧪️tests/protected-group.json) covers all four directions with a separate selected frame, an entered group member, and a fully blocked selection. The native test checks the same cases with a locked and a hidden member, preserves group membership, and verifies the inverse restores the original order.

An independent SQLite order query matched the six expected results in `20261227T082939257Z-13045-kxuub5`. The repository-pinned Rust parser accepted both edited files in `20261227T082939019Z-13046-46at76`. Native execution remains pending. The frozen POC was untouched.
