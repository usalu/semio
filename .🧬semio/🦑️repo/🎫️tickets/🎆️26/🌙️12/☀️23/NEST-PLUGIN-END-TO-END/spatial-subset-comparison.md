# Spatial subset-sum comparisons across target scales

The portfolio compares feasibility before used volume for Subset Sum. Previously the same absolute tolerance applied to every objective. At a 0.000000001 mm³ target this could ignore substantially different used volumes, or prefer a slightly overflowing solution based on a later score column. The first two columns now use the subset target's floating-point scale. Other objectives and geometric tie-breakers retain their previous policy.

The volume tolerance calculation remains finite for large finite limits. Admission and verification compare the overage with the tolerance, avoiding overflow when adding it to a near-maximum limit. The bounded volume-selection heuristic and geometry checking still determine which physically feasible alternatives are explored.

The language-neutral fixture reproduces the old close-score failure and exercises comparisons, tolerance and admission against SQLite. The real spatial engine compiled and passed the independent reservation/publication probe after the change. The full component and mounted browser remain unverified.


The full engine probe also reached both small-volume subset targets from the fixture, with the expected selected kinds and no geometry violations.
