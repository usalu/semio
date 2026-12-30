# Image selection fit

The Draw scene emits image geometry as a nested image extent and affine transform. Canvas navigation previously omitted that extent, so selecting an image and using Zoom to selection had no bounds. Navigation now includes all four transformed local image corners; a source crop does not move or resize that drawn rectangle.

The language-neutral `🧪️tests/🧫️fixtures/image-fit.json` covers translation, rotation with negative coordinates and skew with crop. The focused navigation test compares the declared expectations against Three.js `Matrix3` and `Box2`, checks the real session's selection fit camera, and retains existing path/primitive checks. Before the fix run `20261230T085852242Z-91459-8d9rle` had three expected failures; after it `20261230T085905971Z-15165-50jlam` passed all 13 tests and 35 assertions. No browser or native compilation was run.
