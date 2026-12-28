# Unknown things outside `.cache` (27 December, about 23:40; by reading, sizes from the hub only)

**`~/.l`:** each `<4 hex>` folder is declared as a whole (`source-snapshots`): build lanes, pools, snapshot lanes, compiler store. They go on being cleaned by their owners as today.
- `<hex>/x/p-<hash>` (Rust compiler store: 8.7 GB on m20, 5.9 m12, 4.4 m18): no cleaner removes it; needed.
- `<hex>/trash-*`: no remover found except with the whole folder. Size not measured.
- **`<hex>.checkout`** (our owner record) is NOT in the ledger: removed after 7 quiet days; without it the folder of a vanished checkout is never swept.
- `fl-day`, `fl-fleet`, `sp` (173, 212, 0.6 MiB): no writer found in the code, dated today; perhaps by fast-landings.

**`~/.l-<name>`:** no current program writes one; only by `SEMIO_LAND_CACHE` set by hand. The records inside can prove ownership.
**`.r` and the repository cache:** nothing unknown of ours on the hub. Linux and Windows not checked.

**Decision (`cache-gc-unknown-stays-3-stage`):** named, never removed; `<hex>.checkout` declared; `~/.l-<name>` only with records that prove a vanished checkout; wholly empty old folders by `rmdir`.
- `fl-day` and `fl-fleet` belong to fast-landings (copies for checks, they delete them themselves); `sp` (a "stop proof", 600 KB) has no owner yet.
