# Row 13: ledger layout addition (monthly per-surface snapshots)

To be applied by energy-engine **in the same layout change** as rows 5+7 (`wave-a.md`). Nothing here overlaps them:
no directory, summary, zone or series offset moves. `E` = the engine, `L` = `E/🧾️results/📒️ledger`. Not compiled.

## Bytes (little endian)

| Where | Bytes | Content | Filled by |
| --- | --- | --- | --- |
| header 48..52 | 4 | `u32` sized zones (rows 5) | `record_sizing` |
| header 52..56 | 4 | `u32 F` = faces = opaque surfaces + fenestrations | `Ledger::admit` |
| header 56..60 | 4 | `u32 B` = offset of the face block from the ledger start | `Ledger::admit` |
| header 60..64 | 4 | zero, free | |
| `B` = end of the series samples (the old image end) | 64 | per field `[f64 min, f64 max]` of the monthly kWh over all faces and **closed** months; admitted as `+inf, -inf` | `record_face` at a month's last day |
| `B + 64 + (face * 13 + slot) * 16` | 16 | 4 `f32`: **cumulative** kWh since run start `[conduction loss, conduction gain, solar transmitted, solar absorbed]` at the end of month `slot` | `record_face` at each day close |

Extent grows by `64 + F * 208` bytes (10 000 faces: 2.1 MB). `face` is the `publication_entry` index = ESF2 row
(opaque partition, then windows). `slot` is `months_elapsed` (0 for the first month; `gap-designs.md` says
`months_elapsed - 1`, which is wrong for the current code). Month value = `slot - (slot - 1)`, taken from the stored
`f32`, so writer scales and reader values are bit-identical.

A month is selectable once closed: its last hour is in `hours_filled`. Running publications therefore gain months one by
one and never show a partial or negative one. The scales are kept in the image, so a repaint costs 2 reads per face and
no pass over the data.

## Writer (`L/🦀️.rs`)

```rust
/// 🗓️ Month slots per face: a year that starts inside a month touches thirteen.
pub const FACE_MONTH_SLOTS: usize = 13;
const FACES_AT: usize = 52;
const FACE_BOUNDS_BYTES: usize = 4 * 16;
const FACE_SLOT_BYTES: usize = 4 * 4;
const fn face_block_bytes(faces: usize) -> usize { FACE_BOUNDS_BYTES + faces * FACE_MONTH_SLOTS * FACE_SLOT_BYTES }
```

- `LedgerPlan`: `pub faces: u32,`; `from_model`: `faces: (model.surfaces.len() + model.fenestrations.len()) as u32,`.
- `Ledger`: `start: (u16, u8, u8), faces: usize, face_at: usize, month_closes: bool,`.
- `extent`: add `face_block_bytes(plan.faces as usize)` to the result (checked).
- `admit`: `let face_at = series_data + sample * 4; let total = face_at + face_block_bytes(plan.faces as usize);`, after
  the resize write `F` at `FACES_AT`, `face_at as u32` at `FACES_AT + 4`, and `+inf, -inf` for the four bound pairs.
- `begin_hour`, after the month bookkeeping (one `date_of` per day, not per face):

```rust
self.month_closes = hour + 1 >= self.hours || (hour % 24 == 23 && date_of(self.start, hour + 1).1 != month);
```

- New method:

```rust
/// 🧱️ Stores one face's cumulative energies in J for the open month; a closing month widens the scales.
pub fn record_face(&mut self, face: usize, joules: [f64; 4]) {
    let slot = self.months_elapsed as usize;
    if self.month == 0 || face >= self.faces || slot >= FACE_MONTH_SLOTS {
        return;
    }
    let at = self.face_at + FACE_BOUNDS_BYTES + (face * FACE_MONTH_SLOTS + slot) * FACE_SLOT_BYTES;
    for (field, joules) in joules.into_iter().enumerate() {
        let total = (joules / 3_600_000.0) as f32;
        self.bytes[at + field * 4..at + field * 4 + 4].copy_from_slice(&total.to_le_bytes());
        if self.month_closes {
            let before = if slot == 0 { 0.0 } else { f32::from_le_bytes(self.bytes[at + field * 4 - FACE_SLOT_BYTES..at + field * 4 - FACE_SLOT_BYTES + 4].try_into().unwrap_or_default()) };
            let value = f64::from(total) - f64::from(before);
            let bound = self.face_at + field * 16;
            self.set_f64(bound, self.f64_at(bound).min(value));
            self.set_f64(bound + 8, self.f64_at(bound + 8).max(value));
        }
    }
}
```

## Pipeline (`E/🧪️sim/🔍️pipeline/🦀️.rs`, `step_ledger_hour`)

Inside `if let Some((_, energy)) = state.per_surface.publication_entry(..)`, before the zone lookup (no new job items):

```rust
ledger.record_face(self.ledger_cursor, [energy.conduction_loss_j, energy.conduction_gain_j, energy.solar_transmitted_j, energy.solar_absorbed_j]);
```

## Reader (`L/👁️view/🦀️.rs`)

`LedgerFigures::read`: the final length check becomes `offset + face_block_bytes(F) == source.len()` with `F` read at
`FACES_AT`. Add:

```rust
/// 🗓️ The monthly per-face figures of an image, read without the directory.
#[derive(Clone, Debug, PartialEq)]
pub struct FaceMonths {
    pub faces: usize,
    /// 🗓️ The closed months as `(year, month)`.
    pub periods: Vec<(u16, u8)>,
    pub bounds: [[f64; 2]; 4],
    records: usize,
}

impl FaceMonths {
    pub fn read<S: LedgerSource>(source: &S) -> Option<Self> {
        let mut header = [0; LEDGER_HEADER_BYTES];
        source.read(0, &mut header).then_some(())?;
        let word = |at: usize| u32::from_le_bytes([header[at], header[at + 1], header[at + 2], header[at + 3]]);
        let (hours, filled, faces, block) = (word(8), word(12), word(FACES_AT) as usize, word(FACES_AT + 4) as usize);
        if header[..4] != LEDGER_MAGIC || block.checked_add(face_block_bytes(faces))? != source.len() {
            return None;
        }
        let mut scales = [0; FACE_BOUNDS_BYTES];
        source.read(block, &mut scales).then_some(())?;
        let mut bounds = [[0.0; 2]; 4];
        for (end, value) in bounds.iter_mut().flatten().zip(scales.chunks_exact(8)) {
            *end = f64::from_le_bytes(value.try_into().ok()?);
        }
        let start = (word(16) as u16, word(20) as u8, word(24) as u8);
        let (mut periods, mut hour) = (Vec::new(), 0);
        while hour < hours && periods.len() < FACE_MONTH_SLOTS {
            let (year, month, day) = date_of(start, hour);
            let end = hours.min(hour + u32::from(days_in_month(year, month) - day + 1) * 24);
            if end > filled {
                break;
            }
            periods.push((year, month));
            hour = end;
        }
        Some(Self { faces, periods, bounds, records: block + FACE_BOUNDS_BYTES })
    }

    /// 🧱️ One face's four kWh of one closed month, two bounded reads.
    pub fn kwh<S: LedgerSource>(&self, source: &S, face: usize, month: usize) -> Option<[f64; 4]> {
        if face >= self.faces || month >= self.periods.len() {
            return None;
        }
        let total = |slot: usize| {
            let mut bytes = [0; FACE_SLOT_BYTES];
            source.read(self.records + (face * FACE_MONTH_SLOTS + slot) * FACE_SLOT_BYTES, &mut bytes).then(|| [0, 4, 8, 12].map(|at| f64::from(f32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]))))
        };
        let now = total(month)?;
        let before = if month == 0 { [0.0; 4] } else { total(month - 1)? };
        Some([0, 1, 2, 3].map(|field| now[field] - before[field]))
    }
}
```

## Literals and tests owned by energy-engine

- Every `LedgerPlan` literal gains `faces`: `L/🧪️tests/🦀️.rs` `plan()` and the editor's
  `📊️results/📑️report/🧪️tests/🦀️.rs` (`faces: 0,`).
- Add to the ledger test: two faces over two months, `record_face` at every day close; assert `FaceMonths` periods
  appear only after the month's last `end_hour`, the values and the scales; extend `🐍️results-ledger-oracle.py` (SQLite)
  with the per-face cumulatives. The wire layout is already checked independently by `🐍️month-colours-oracle.py`.
