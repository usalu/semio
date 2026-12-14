# House dimension quantity continuation

Five source-ordered `Semio_DimensionValue` sets occupy IFC rows #5107–5121. Their published totals are 10, 10, 10, 0.37 and 8, attached to annotation products #3434, #3457, #3498, #3522 and #3545. `verify-house-dimension-quantities.py` checked exact row classes, values, relations and products in both retained IfcOpenShell captures.

The private four-file delta `🗑️generated/house-paid-dimension-quantity-publication-delta` has manifest SHA-256 `e6b4d24808cbb786deca1fdbca88c441a78cc566e543de1145db44a750514cbb`. It captures each paid source dimension total before retiring its layout, checks the existing typed annotation containment receipt at publication, and publishes sequentially after the final zone group. All composed Rust files parsed with rustfmt. Compilation and the funded runtime fixture were not run.
