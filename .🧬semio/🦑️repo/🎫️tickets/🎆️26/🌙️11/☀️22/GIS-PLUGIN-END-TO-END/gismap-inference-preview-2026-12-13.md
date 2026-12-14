# Map Inference Panel Preview

The inference panel now fits the offered bounds using one scale for both coordinates in its 100×100 SVG. Portrait and landscape bounds keep their proportions. A valid zero-width region draws a centered line. When both spans are zero, the panel renders a circular point marker.

The previous test oracle repeated the normalization formula from the renderer, and its sole square case could not detect rectangular distortion. The new neutral fixture checks seven inputs against an independent Python rational-coordinate transform. The first failing run reproduced a distorted portrait in `20261212T232954497Z-57593-28fjk2`. The point-marker assertion also failed before the production branch was added in `20261212T233103035Z-58076-w5fgsy`. The focused test passed in `20261212T233116282Z-58176-dqb2tq`. The original square fixture still matches the exact authored path in `20261212T233408859Z-59184-pygae4`.

Chrome rendered the SVG geometry produced by the actual projection in `20261212T233314743Z-58874-5ob559`. It measured six valid fixtures, including a centered 25×100 portrait path and a centered 6×6 point marker. That run isolated SVG rendering from the inference panel and the live Hub. The complete managed Map test-file route still cannot start while the dependency store times out.

The separate Hub inference quartet contains older guest submission calls that omit the now-required request and work limit fields. It does not currently establish live browser inference. The current native GIS smoke and signed shell verification remain separate gates.
