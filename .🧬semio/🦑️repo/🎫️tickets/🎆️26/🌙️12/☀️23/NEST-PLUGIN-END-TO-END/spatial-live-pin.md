# Pinning a live spatial placement

The working lane can show a different placement from the incumbent and, during squeeze, from its underlying load. Pin previously looked up the incumbent first, so the pinned part could jump away from the displayed pose. Pin now selects the leading lane working body first, falling back to the incumbent when that body is absent.

The language-neutral fixture and schema describe warm placements with space for a different solver placement. The Rust regression waits for a visible working placement that differs from the incumbent, pins it and checks it remains pinned through continued search. The fixture schema was independently validated with AJV; the native regression remains pending the shared build queue.
