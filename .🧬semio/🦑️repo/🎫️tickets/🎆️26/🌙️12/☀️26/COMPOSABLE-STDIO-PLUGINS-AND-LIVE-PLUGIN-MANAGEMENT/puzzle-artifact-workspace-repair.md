# Puzzle artifact workspace repair

Corrected node-lifecycle and create-node-preparation package.workspace paths to the 2D artifact workspace. Added explicit 2D workspace members for row-algebra, board-import, recorder, node-lifecycle and create-node-preparation. Delete preparation was already a 2D member. Removed the two node owner rows and the 5D geometry row from the enclosing Puzzle plugin workspace: each is owned by a nested artifact workspace and lies under the plugin exclusion.

The SQLite-backed TOML membership proof passed for all five 2D owners and the 5D geometry owner (run 20261229T185539562Z-49725-l2q3bp, 18 assertions). A read of their inherited normal, build and dev dependency declarations found none missing from the 2D workspace (20261229T185547880Z-50490-6gzac4). No lock command was started; the coordinator owns the queued 2D lock update and must ensure it captured these changes.
