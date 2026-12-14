# Fix Cooling Office Desk to Face Chair

In Kühlung `Beat1_OfficeRoom` (Bürohülle), chairs were side-elevation (facing right) while desks used the long-side elevation with the monitor facing the camera — not usable together.

## Fix
- New cast `cooling-internal-gains-desk`: `height-adjustable-desk` / `seated-height` / thermal / **viewpoint `front`** (end-on desk, monitor at the back edge toward the chair).
- Clip no longer maps `desk` → `shared-desk`.
- Chair offset `-0.55 m`; desk heat spot `(0.15, 0.95)`.
- Language-agnostic test locks desk `front` vs chair `elevation`.

## Verify
Preview re-render of `Cooling_02_InternalGains` / `Beat1_OfficeRoom`: desks read as T-profile end views with the monitor on the far side of the top, chairs on the left facing them. See `verify-office-desks-fixed.png`.

Full Kühlung 1080p master still has the old orientation until that chapter is force-re-rendered at `final`.

## Follow-up
- Geräte sum-card laptop scaled with `CARD_LAPTOP_METRE = 1.35` (was sharing `CARD_METRE = 0.6`).

## Cumulative beat
- Removed floating raffstore glyphs from `Beat4_CumulativeLoad` (nonsense on the Qi sum).
- Lowered lever chips (`arch.next_to(total, UP, buff=0.18)`).
