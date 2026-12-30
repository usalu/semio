# Root Bun workspace lock roster

Worker g1-m21 rejected the frozen root lock. Local inspection `20261228T193301910Z-68512-3fstoh` and the roster preflight found the same stale entry. The root manifest enumerated 134 workspaces with existing package manifests, while the lock recorded 135. The sole extra was the PointPlot Rust directory, which has Cargo.toml but no package.json; its stale package link had no other references in the lock.

The root manifest remains authoritative. Removed only that lock workspace block and its link after comparing the complete lock with the inspected snapshot. The authored root-bun-roster-preflight.mjs failed on the stale workspace before the repair and passed afterward; all 134 workspace names match their package manifests and the corrected lock differs from the snapshot only by the two intended blocks. This verifies the observed stale-roster guard, not a complete frozen install. No dependency synchronization or lock regeneration was started while the canonical capture was queued.

Bun 1.4.2 accepted the repaired root in an offline frozen lock-only dry run (`20261228T193534883Z-74250-315r0m`, exit 0). The full dependency installation remains pending.
