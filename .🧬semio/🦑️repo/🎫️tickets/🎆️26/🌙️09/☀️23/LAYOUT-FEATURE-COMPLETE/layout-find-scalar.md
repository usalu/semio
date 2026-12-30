# Linear text matching in Layout Find

Find now builds a prefix table for the folded query and makes one pass over story text. Accepted matches consume their range. Rejected boundaries keep an eligible overlapping prefix. Offsets and lengths remain Unicode scalar counts.

Six fixtures compare the actual Rust matching function with JavaScript’s Unicode regular-expression engine. The repeated-prefix case checks exact scalar equality operations to avoid machine-dependent timing thresholds.

- Red `20261228T094908760Z-49734-e79x4q` used 117,473,281 comparisons.
- Green `20261228T094941282Z-51071-m3i15x` used 106,494 comparisons and matched all six fixtures.
- Remembered Find and Replace regression `20261228T094941278Z-51069-poqr0m` passed five cases and eight edits.

The mounted Rust command test remains unrun. The active Pages proof predates this live source change.
