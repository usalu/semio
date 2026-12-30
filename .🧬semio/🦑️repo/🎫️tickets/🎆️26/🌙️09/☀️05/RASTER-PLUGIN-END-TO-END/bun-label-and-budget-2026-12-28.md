# Raster Bun label and budget failures

The shortcut and history fixtures expected Outline/Kontur while the live app assembly declares Stroke/Kontur. Both fixtures now match the product label; the two focused suites passed 41 tests.

The image-storage test exposes a product notice regression. `import_too_large_code()` selects `raster.import.image-too-large` for the normal-device JSON image budget, but that notice now describes one oversized image and omits the combined 50,331,648-byte budget. The small-device variant describes the combined budget. The test should remain: restore an accurate localized normal-device budget notice in the product and regenerate its descriptor through the release owner.
