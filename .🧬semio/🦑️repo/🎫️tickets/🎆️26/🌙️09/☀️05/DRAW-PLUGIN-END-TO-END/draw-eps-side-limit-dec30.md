# EPS raster side and input-halo limits

A thin 17,000 × 2 unit translucent path would request an image wider than the child raster's 16,384-pixel side limit even when its area fit the old budget. The shared EPS fixture checks that the produced image respects the side limit in both writers. The TypeScript case passed in 20261230T171614588Z-72841-yrkwmc.

EPS planning now records the maximum symmetric source halo of any member separately from directional output bounds. The halo passes through merged-scope planning and final placement to the shared bounded raster extent. This preserves the raster child's existing input-halo authority and respects its expanded image constraints.

The combined SVG and EPS TypeScript suites passed 42 tests and 78,772 assertions in run 20261230T171757896Z-20500-vs0dwm. Native shared-fixture coverage was added but has not run because native work is queued under host memory pressure.
