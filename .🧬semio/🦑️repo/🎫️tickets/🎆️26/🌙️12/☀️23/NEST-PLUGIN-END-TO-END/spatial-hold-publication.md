# Spatial hold publication

The retained 3D run now keeps its preview outbox and pending solver frames when it receives the same still-pending hold again, or receives an empty hold with no active, staged or cancelled-reservation state. A changed target hold still triggers a rebind. A real copy release still clears its staged state and publishes the next layout.

The focused fixture checked the shipped session hold method with independent SQLite across nine cases. It includes a real release, an unchanged pending release, reservation cleanup and target-only motion. The browser has yet to exercise this path on a fresh package.


The Sheet run now applies the same publication rule for repeated holds. It still processes a real release, clears revoked reservations, and retains the effect of a changed sheet target. The shared held-publication corpus passes 17 comparisons across both editors. The 2D change landed after the current frozen release cut.
