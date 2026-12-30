# Choices that are offered but that the calculation does not know (13 norms without EN 1990 and EN 1995)

Read on the live tree, no builds, nothing changed. Tool: `rustB-design-case-choices.mjs <norm>` (from the repository root).

Proof on the known faults in live: EN 1995 T-60/T-61 `load_case` "udl", "two_span_udl", "two_span_point" fall into `_ => 0.0`; T-45 `side` "tension"/"compression" are only compared with "support"; EN 1990 E90.16 `set` offers "A" (refused) and lacks "C-geo2" (accepted). All three are found. EN 1995 T-22 `load_pos` (offered centroid/top/bottom, compared with compression/tension) shows up too.

Every hit below was confirmed by reading the code. Statements about what the standard says are from memory, not checked against the text, and marked "norm knowledge".

## Favourable or possibly favourable

| Norm | Where / field | Value | What is calculated |
|---|---|---|---|
| EN 1992 | document `members[].punching.columnPosition` (flat slab check) | wall end | `resistance-and-serviceability-checks` maps only Edge and Corner, `_ => Position::Interior`: u0 = 2(c1+c2) instead of min(c2+3d, c2+2c1), so v_Ed at the column face is too small. The design-case path maps wall_end correctly. |
| EN 1996 | M-07 and document checks, `situation` (German annex) | transient | `AnnexParams::for_document` and `masonry-catalogue` treat Transient like Accidental and take the lower accidental gamma_M. Deliberate in code; norm knowledge says DIN EN 1996-1-1/NA Table NA.1 gives persistent and transient the same gamma_M. Owner to check. |
| EN 1996 | M-61 `support` | cantilever not offered | The code knows cantilever (l/d 7) and continuous (26); the picker offers pinned/simple/fixed, all calculated as simply supported (20). A cantilever can only be entered as one of these and gets 20 instead of 7. |
| EN 1996 | M-30 `support` | cantilever not offered | Code knows cantilever (w h^2/2); picker offers pinned/simple/fixed (w h^2/8, /8, /12). A free-standing wall gets a quarter of the moment. |
| EN 1997 | RW-07 `kind` | fixed_earth | Only "cantilever" is compared; fixed_earth is solved as free earth support (shorter embedment). RW-12 handles it correctly. |
| EN 1991 | E14.08 `roof_type` | monopitch, hipped | `face_cpe_candidates` only asks `contains("flat")`; both get the duopitch table. `hipped_cpe` exists and is used by the document wind faces, not here. Direction depends on zone and pitch (not computed); monopitch can have higher suction. |
| EN 1991 | document `roofs[].roofType` | monopitch, cylindrical | Same function: both get duopitch wind coefficients (snow handles cylindrical). "hipped" is accepted by the code but not offered by this picker. Direction not computed. |

## Direction depends on the inputs

| Norm | Where / field | Value | What is calculated |
|---|---|---|---|
| EN 1997 | SLS-01 `shape` | circle_flexible, circle_rigid, factor | Fall into `_ => rectangle centre stress` (needs b, l). The code also accepts strip and two_to_one, which are not offered. |
| EN 1997 | SLS-01B `shape` | rect, circle | Fall into `_ => flexible circle formula 2pa(1-nu^2)/E`. |

## Unfavourable (refused or conservative)

| Norm | Where / field | Value | What happens |
|---|---|---|---|
| EN 1996 | `material` (M-02, M-60, M-90 and others) | natural_stone | Offered, refused: "unknown material natural_stone". ("aerated" is accepted and not offered, a synonym of aac.) |
| EN 1991 | E11.03 `category` | the other annex's categories | The picker offers both annexes together: A, B are refused under the German annex; A1-A3, B1-B3, C6, D3, T1, T2, Z under the recommended values. |
| EN 1991 | E11.04 `category` | the other annex's categories | Accepted silently; no table row, so presumably no reduction (not traced into alpha_a/alpha_n). |
| EN 1991 | E11.05 `category` | F, G, H, T1, T2, Z | Refused: "no barrier line load". |
| DIN 4108-2 | summer overheating, `nightVentilation` | high | Treated exactly like moderate (`matches!` into one bool). Norm knowledge: Table 8 gives high night ventilation a larger share. |

## Read without effect

| Norm | Where / field | What happens |
|---|---|---|
| EN 1996 | M-90 `mortar` | Offered for the fire check, `m90` never reads it. |

## Not hits (checked)

- "unconfirmed / unknown / unreviewed" placeholders of EN 1998 and DIN 4108: all end in unverified results, never in a pass. All reported EN 1998 keys that looked unread are read through `read(...)` closures or key tables.
- One value per match handled by `_` on purpose (EN 1992 cement N, ground none, system simply, stage after_losses, exposure classes with one shared crack limit).
- Accepted but not offered without a wrong result: EN 1993 lattice joint "gap-n"/"overlap-n" in C93-17, bolt classes 4.8/5.8/6.8; EN 1991 wind zones K-N; DIN EN 16798 usage kitchen/corridor; DIN V 18599 carrier aliases.

## Not covered

- Readers in TypeScript or Python; only the Rust calculation was read.
- A value that one `match` accepts and a later step treats as default is found only for Rust enums, and those 100 catch-all matches were only sampled. Open: EN 1999 `SectionKind::Free` falls into the I-section default in several section functions (not verified).
- ISO 16757 and VDI 3805 pickers are mostly catalogue data, not calculation choices; the field-metadata reader may miss lists there.

## Counts (fields)

| Norm | favourable | open direction | unfavourable | no effect |
|---|---|---|---|---|
| EN 1991 | 2 | 0 | 3 | 0 |
| EN 1992 | 1 | 0 | 0 | 0 |
| EN 1996 | 3 | 0 | 1 | 1 |
| EN 1997 | 1 | 2 | 0 | 0 |
| DIN 4108 | 0 | 0 | 1 | 0 |
| EN 1993, EN 1994, EN 1998, EN 1999, DIN EN 16798, DIN V 18599, ISO 16757, VDI 3805 | 0 | 0 | 0 | 0 |
