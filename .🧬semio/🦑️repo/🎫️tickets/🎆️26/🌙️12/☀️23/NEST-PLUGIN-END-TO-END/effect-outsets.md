# Directional effect outsets

Restored the missing Canvas2dHost effects export using directional blur and shadow extents, with the same three-deviation and rounding allowance as compositing effectSpread. Direct checks passed for asymmetric and fractional offsets, and focused tests compare maximum expansion against effectSpread.
