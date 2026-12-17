# Passive correlation binding (689 s, 345 outlet polls, ring t0 step 1 s, 2 s bins, lag -1..+1)
Strict rule (r >= 0.8, margin >= 0.2, one-to-one): no binding accepted; best r is 0.77.
Sanity (calibration-bound, own outlet): m02 0.65, m03 0.67, m07 0.73, m11 0.52, m13 0.57, m14 0.34, m15 0.72, m20 0.76 (each is also its best outlet).
Unbound: m18 -> d885acec7c04.1 r 0.77 (second 0.23), m10 best 0.26, m08 0.11, m17 0.15. m06, m12, m16, m19 not measurable (stale memory.json).
Raw: `pulse-correlate.mjs` (sample/correlate), `🗑️generated/correlation.json`.
