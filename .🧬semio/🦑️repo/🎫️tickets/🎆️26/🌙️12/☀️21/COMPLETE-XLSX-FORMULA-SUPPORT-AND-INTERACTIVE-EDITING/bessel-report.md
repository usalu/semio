# Bounded Bessel functions

BESSELI, BESSELJ, BESSELK and BESSELY each take x and integer-truncated order. Orders 0–8 and absolute x at most 8 are supported; K and Y require x from 0.5 to 8. Invalid orders or nonpositive K/Y inputs return #NUM!, while inputs outside the validated envelope and numerically uncertain near-zero results are unsupported. Each call debits 2,048 work units.

The language-neutral fixture contains 133 standard, 742 random/high-precision near-zero stress, 5 error, and 5 unsupported cases. The actual-kernel standalone check matched SciPy/mpmath within 2e-12 relative error for every accepted case; it conservatively refused 92 stress cases near zeros. The full native evaluator and actor remain unverified.
