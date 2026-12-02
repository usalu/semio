# Create Node Inverse Row Bridge

The shared paged list already owns funded tail movement and empty-page retirement; the existing `OriginalVectorCursor` retires an already owned Vec and does not construct one from paged custody. The new Store helper operates directly on the caller’s existing paged, resident row and output slots. It validates that exactly one row exists, delegates paid pop and page release to the paged owner, and constructs the one-element Vec from an exactly sized boxed slice under its quoted copy, capacity and Work. The Vec remains in the caller’s output slot, and only the completed quote permits the caller to hand it to publication assembly. No second source authority, metadata or Arc is introduced.

A neutral schema and fixture cover the ownership sequence and two values. An independent SQLite/Ajv oracle passed. Rust tests exercise every paid transition, zero Work, each undersized nonzero grant axis, exact observed heap receipts and output ownership. The helper and main Rust test parsed successfully; they have not been built or executed because concurrent Cargo work is active. The helper is an independent Store primitive and is not yet installed in Puzzle 2D preparation.

## Native Fixture Result

Both original Rust inverse-row tests passed. The [ticket runner](check-current-inverse-row-native.py) linked the current helper and the unchanged original Store effect fixture against the matching snapshot-clone testkit dependency graph. Its first attempt used the warmed Puzzle snapshot dependency graph and found that it lacked Value's testing module. The passing run used the Store's own coherent testkit dependency set, with five direct dependencies and 115 reachable units.

The passing laws compare actual Work, heap requests and releases with each receipt, check one-short physical or Work grants, verify the original single row reaches the Vec, and reject missing or duplicated ownership. The fixture uses a scalar row; the mounted Puzzle editor remains necessary to cover a real Delete Node payload and full publication. Receipt `codex-native-inverse-row-testkit-dec02.log`.

The parent subsequently ran the actual Store Rust fixture against coherent testkit dependencies: both native laws passed, including observed heap and Work receipts.
