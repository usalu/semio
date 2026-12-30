# R263 standalone IFC editor release

R263 is staged in the Pages checkout. The eight-file inventory totals 6,624,072 bytes and has SHA-256 `5f9dcb2ce090426ad8f5352e0bab183a8f15f38f3e99897eab007b603ac35bfd`. The user retains commit and push.

Focus Selection uses the authored lines of the selected reference grid to fit its bounds in mixed and grid-only IFC4.3 previews. Chromium checked both modes and focused controls in 4 cases with 27 assertions (`20261229T224548246Z-28399-plun0k`). Real grid coordinates were independently checked with WebIFC and Three.js (`20261229T215416941Z-61509-3c2o4s`). IFC4.3 equivalent scalar input consumes its own draft and preserves newer input. Chromium exercised scalar, locale and focus behavior in 6 cases with 54 assertions (`20261229T224548244Z-28400-o2nfn8`). [Scalar evidence](ifc4x3-scalar-noop-release.md)

Strict virtual and ordinary source validation passed (`20261229T224518831Z-20700-o79x09`, `20261229T224638373Z-42105-e6b9gi`). Two independent reproducible builds authenticated (`20261229T224538924Z-25850-uk40bb`). Installed ordinary build matched all authenticated bytes (`20261229T224645804Z-43980-6g94bi`). Checkout staging and independent comparison passed (`20261229T224720032Z-52299-y3xspo`, `20261229T224720192Z-52500-078thn`).

The full exact Chromium regression passed 245 tests and 2,506 assertions in 193 files (batch `20261229T225409022Z-35976-wd88jt`, verifier `20261229T230321309Z-57587-8o3aa8`), case inventory `78bc0e2978bf846c579f75c31c0aa3caefca3d07f792c5141459136a0a13bf1e`.
