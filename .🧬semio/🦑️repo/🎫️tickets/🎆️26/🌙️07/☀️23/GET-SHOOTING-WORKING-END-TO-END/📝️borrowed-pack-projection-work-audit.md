# Borrowed Pack projection-work compile failure

Frozen 5cc3 Cargo log `.cache/b/r/m/u/l/qe3e9bb/semio-cargo-logs/cargo-artifacts-s1GlNW.log` reports E0599 at borrowed document cursor line 122: `BorrowedProjectedPackCursor` has no `next_advance_work_demand_with_source`. The live value cursor also lacks that method.

The recent document call and store export regression request funded projection, while the value cursor still uses direct `projection_view` and `projection_key_view`. An alias to the existing intrinsic quote would compile but not pay source work and would fail the new nonzero-price regression. That regression quotes 3, settles 2, requires total 4, and checks that an underfunded turn leaves source call count unchanged.

A complete fix must price and fund each selected source view and key before mutation, including both symbol locators in Probe and Find, table and record children, Wire fields 40–41, expression projections, and source-backed chunk reads. Some events select multiple paths or select paths after viewing a value; these events need staged one-projection turns or equivalent source-independent exact preflight. Quote must not inspect source values; short first and later batch grants must preserve cursor and output. Preserve refund of the difference between quoted and actual work.

Evidence: read-only `repo tools exec --light python` source scans and Cargo log inspection; no Cargo build or code changes were made.
