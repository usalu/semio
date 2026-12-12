# Funded clamped wall elevation grid

The rn candidate merges the restricted base and top profiles with the axis ends, trimmed face ends and curved-axis subdivision stations. It evaluates one profile segment at a time, clamps the wall top at each station, publishes the grid in spatial order, and integrates axis and face side areas while each station is published. Grid rows retire before the source attachment edges. The current draft does not compute strip volumes or construct the final IFC mesh from these rows.

The staged fixture checks ordered station positions, minimum wall height, top and base elevations, side area and funded close. Independent GEOS polygon integration produced the expected `8.750005` square metres in `20261211T032551119Z-34009-274las`. Face-area behavior over trimmed and curved real House walls remains unexecuted.

The candidate also combines zf, the source-level IFC wall/opening writer split and authored two-schema comparison with the whole-stage writer. The mounted owner still needs to fund and publish placements for opening turns before that split becomes a production route.

Descriptor `30c32bde21368b8c102e9927b195200019ba38457d2c358139c258e7f6d57486` and patch `8c39c59e7150576b6b7fb2ad2661cd9bb4ede519b5acfdbd002d27c226152628` passed the 36-write, two-pin stage reader `20261211T032551116Z-34011-zt0l3x`, read-only apply `20261211T032551114Z-34010-4hs8l0`, and targeted Rust syntax `20261211T032551131Z-34008-3r8qr9`. Warden remained in warning with 3158 MiB available and 2551 MiB below the target at the start of the pass. No Rust runtime or acceptance completed.
