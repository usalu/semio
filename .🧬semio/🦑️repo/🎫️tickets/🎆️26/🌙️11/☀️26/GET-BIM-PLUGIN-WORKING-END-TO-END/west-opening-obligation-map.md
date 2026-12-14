# West Opening Obligation Map

In the historical House IFC, the West wall #685 uses full extrusion #680. Opening o-b-light-w occupies #1058–1065: its placement #1060 is relative to host placement #679, its rectangle #1061 is .8 by .37, and #1062 extrudes .5. IFCRELVOIDSELEMENT #1066 links wall #685 to opening #1065. Window fill #1067–1076 is separate; IFCRELFILLSELEMENT #1077 links opening #1065 to window #1076.

In staged spine candidate 8f1d64dc9e47b171a6fe746ffb62d6fbcdc646534d4a6bcc7060277710d3c8d5, OriginalWallOpeningIndex opening-frames lines 323, 369 and 377 scans and retains matching opening ordinals against the same read and host, with bounded row_step. A paid deferred obligation can bind that retained index to the actual emitted wall and placement receipt at host commit, then drain in authored opening order. The index itself does not establish completed void/fill work or stop graph finish. Nonempty openings must not be accepted as complete without durable obligation, finish and cancellation ownership.

IFC root step_flat_opening_issued lines 6108–6148 is IFC2X3-only and calls synchronous opening_from_plan on the staged graph; step_opening_issued and step_opening_inner lines 6180 and 6229–6245 use the ordinary synchronous writer. Neither is an original paid IFC4 opening receiver. Existing OriginalFlatOpeningCuts and OriginalHostCutUnion are inference geometry/quantity owners, not published IFC void/fill receipts.

SHA-256 live/staged IFC root: df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e / 4353db2148296e758c0ebc2f840e7b8aa6d61fedf0e2c1841b39e332c8889b33. Live/staged opening-frames: 6b2e4f8d08495ea5bc8cc3e7df20988ff205ffcdaac33aa2c24144d4c8765e41 / 24cc1ea54fdd984d5862bf77c57c571f0ab372db9249761fbc88617180a4aa79. No build was run.
