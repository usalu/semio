# BCF labels and creation date candidates

The isolated zcc-bcf-labels successor retains the completed Priority owner and iterates source-held labels in authored order, escaping each through a bounded cursor. No labels advances without emitting a Labels element. Source and escape pending conditions are validated before the commit charge; the next label index is checked before mutation. The staged regression covers House labels and an empty label list. Python zipfile check 20261212T093349943Z-35033-63kdt6 independently confirmed the historical House sequence through the CreationDate opening.

The separate zcd-bcf-date successor consumes the completed labels owner, scans the original date a byte per turn, then emits the ordinary normalized CreationDate with bounded escaping. The staged House regression covers its Z timestamp with and without labels. Other date normalization cases need independent vectors and Rust execution. CreationAuthor and optional AssignedTo and Description remain outstanding; neither candidate is mounted.

Both Rust regressions are uncompiled and unrun. zcc IFC 0491feec97ea0933f5badf1328a95218814599d6bafcbdd30f08b57ecd5cf79e, test b6c9c8de2015cc50283d4c3fa356e4c97035a97dfe9c37f6ab8471e125160f37, XML 60d2067f626d0b0a1702fcc3eb0474435dbf572019dba7ad649ba7f9b4539123. zcd IFC 8942c867dc450f0ac1a21375d6fb11aa5e607f9e74fb1f9d0277397745d3c0f4 and test 988998269dbad210b74ad1b59380fbae6a5666bd4933d34211531114f71e07fb. Review resource accounting and validate against the current composed cut before integration.

## Date validation review

The updated zcd date cursor validates source availability, escape binding, scan bounds, phase/index and integer overflow before charging retained state. Commit validates phase, zone, offset and pending escape before charging, and its following transitions use the checked values. Its XML dependency adds a read-only source-binding check. This audit is source-level and does not establish a Rust build or a runtime effect receipt.

A language-neutral TSV contains six date cases: date-only, Z, positive and negative offsets, fraction and missing zone. Python datetime matched all six in 20261212T093945596Z-40595-nt6odv. The staged Rust test compares each case to the existing warm date_time formatter and the issued cursor output, with and without labels; it remains uncompiled and unrun.

Superseding zcd postimages: IFC 13c0542f78b6a517d7d9cca3741cea759cf81cdf61b93bf31bc77cb7c99c72cd; test 531039916ba8fe65f103195bd7c28cc0f38862beccee37479072cbcdc151f9ff; XML 9bc9d7c5a38d18dad76ea138d5d5ff89f5201522bf21cfb62d32e49f01d37990; TSV 4fd4a431320731f027bb8ee01478cc1372eb6596709ac40a3b55d7aafec9cc1a. Author and optional fields remain unimplemented.
