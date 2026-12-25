# 🧅️ Nest: tool-run operations (root cause and publishing design, for 2D and 3D)

## Root cause of `checksum mismatch in header at offset 20`

The fault is in the **build copy `~/.rb/nest`**, not in the live tree.

| | `OpBinary::encode_op` in `🚪️io/💾️binary/🧬️mutations` | declared receiver | result |
| --- | --- | --- | --- |
| `~/.rb/nest` (older cut) | `encode_wire_value` (bare record body) | `artifact_persisted_pack_value_operation!` + `original_pack_value_operation_receiving!` (full pack file) | refused |
| live tree | `encode_pack_value` (full pack file) | same | consistent |

The run driver receives every provisional op through the Store's original receiver
(`⏯️tool-run/🎞️tick/🎮️operations` `decode` -> `admission.admit`). For a full pack receiver the retained header
cursor (`🎒️pack/📐️format/🎮️retained/⚓️catalog-and-anchor-cursors`) compares the CRC at bytes 20..24 before it
looks at the magic, so a bare wire value gives exactly this message.

Rule (check 3D against it): the encoder and the two macros must agree.

- `encode_pack_value` + `decode_pack_value` <-> `artifact_persisted_pack_value_operation!` + `original_pack_value_operation_receiving!(T)` (nest 2D live).
- `encode_wire_value` + `decode_wire_value` <-> `artifact_persisted_wire_value_operation!`-style raw receiving, `original_pack_value_operation_receiving!(T, raw)`.
- puzzle 3d uses a third consistent pair: `dsl::variants_binary::encode_tagged_op` + `original_tagged_operation_receiving!` + `artifact_persisted_binary_operation!`.

## The 4096-byte limit

`👥️member-owners-and-visitors` line 175 is the fold of **member (composed child) stores** only
(`🧵️instance/🪆️children`). A run on the root document (nest2d) goes through `🎞️tick/🎮️operations`, which pages
ops of any size. So it was not the cause. Ops are still cut to 4096 bytes (works when the artifact is composed,
and keeps every fold step small).

A second, real limit: one encoded tick is at most 262144 bytes (`TOOL_RUN_TICK_BYTES_MAX`); a single
`set-placements` of a few thousand rows would fault with a tick-encode error.

## Publishing design

1. `layout_ops(rows)`: encode all rows as `set-placements`; while an op exceeds 4096 bytes, split its rows in
   halves. The first piece stays `set-placements`, every later piece is `move-placements` (upsert by
   `(partId, copy)`, so it adds rows: `🧬️mutations/✋️move-placements/🔺️diff`, `support::upsert`).
2. A restatement is `retract_to(0)` followed by all pieces. At most 128 KiB of ops go into one tick (the other
   half is the preview payload chunk); the rest follows in the next ticks, and `restating()` stays true until the
   last piece is delivered, so accept never takes a partial layout.
3. `warm_rows` (restart and revalidate) replays all provisional ops: `set-placements` replaces, `move-placements`
   upserts.
4. All ops of a run are accepted as one history entry, so undo stays one step.

## Stand-ins added while testing (24 Dec, delete when the originals arrive)

Both are for framework files changed by others whose counterpart never reached this Mac; without them nothing that
depends on `semio-plugin` compiles natively.

- `🗃️document/🗄️document-archive-load/🦀️.rs`: `STALL_WAIT_CREDIT_US = 5_000_000` (value from the ladder fixture).
- `🛂️manifest/🖼️view-model/🦀️.rs`: `ViewModel::copy_extent` returning `(usize::MAX, usize::MAX)`, which keeps
  `⚛️reactor/🪟️surfaces/read.rs` on its stepped copy.

## Inverse order (found by the 2D laws; 3D already does this)

A leaf's inverse list is applied **last first**. 2D listed `delete-part`, `delete-stock`, `change-part` and
`change-stock` forward, so undo restored placements before their part or stock existed. Fixed, and those four plus
`move-placements` now declare `x-semio-inverse-rows: {"fixed": 2}`.

## Test notes

- Test binaries run directly need `RUST_MIN_STACK=67108864` (as `.cargo/config.toml` sets for cargo runs; the mounted
  store test needs between 2 and 4 MiB in debug) and `bun` on `PATH` for the sqlite oracle.
