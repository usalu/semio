# Straight grid with an intermediate authored vertex

The dedicated browser test `ifc-grid-collinear-browser.test.ts` uses the official grid-placement IFC as its control and inserts only a new Cartesian point #3000 (11500.,0.) into the original straight #111 polyline from #103 (0.,0.) to #107 (23000.,0.). It checks 10 displayed grid axes, compares mixed-view body canvas pixels with the control after Top/Fit, isolates the drawn grid and measures the first axis as 23 m, and checks native download bytes. Isolating makes the grid available to the measurement picker, which otherwise prefers body surfaces.

The baseline virtual package `🗑️generated/grid-tag-index-a`, inventory `50244decb986a3f22a44e83e9becc10d10381523cd88ca22abec01dbd0d0871e`, gives the expected red `20261229T235207787Z-51732-x8tkg7`: the original passes all its checks, then the collinear derivative draws zero axes rather than ten. The prior exploratory run without isolating the grid was not an applicable mixed-view grid measurement test and was corrected before this red.

Browser test SHA-256: `57fc73ceb764dcc0848e22b06163b0687e9bb0e6f8b7400425404d7de517bb6b`. Exact R279 virtual package `🗑️generated/r279-a`, inventory `47bf3e4d576c154f193601d293702c2cf6933d03d748a0c4dd70b97e9e366526`, passes the complete browser regression: `20261229T235629468Z-56880-0wk0yk`, 1 test / 12 assertions.
