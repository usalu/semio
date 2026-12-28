# Spherical grid probe

Independent Python evaluation of the sphere subdivision formula at tolerance 0.02 and radius 1. Samples include the centroid and three interior points per triangle. This numerical probe does not execute Rust.

For a triangle, parameter variances and absolute covariance are at most one quarter of their squared ranges and range product. The sphere interpolation error is therefore at most one eighth of Huu·du² + 2Huv·du·dv + Hvv·dv². Youngs inequality splits the cross term between the two grid axes; the subdivision formula keeps this interpolation bound at most half the deflection, reserving the other half for f32 position conversion. The Gram matrix row-sum bounds the affine frame operator norm.

- quarter band: divisions 10 × 7, maximum sampled error 0.00521766128819429
- hemisphere: divisions 36 × 18, maximum sampled error 0.0042251485537064745
- full latitude: divisions 39 × 28, maximum sampled error 0.004276488600493968
