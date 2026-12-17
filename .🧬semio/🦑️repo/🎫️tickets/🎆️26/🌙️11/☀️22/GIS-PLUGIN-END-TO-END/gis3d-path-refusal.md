# GIS3D Path Refusal

The GIS3D log `gis-resume-gis3d-after-replication-facade.log` records source admission completing 975 of 975 units, then the native build refusing an absolute materialized path over 256 characters. The refusal originally omitted the path, and the recorded output does not establish which path was rejected. The following code runs storage recheck and compiler recipe planning, each of which can inspect paths; selecting one as the culprit from the log would be speculation.

The existing bilingual lease refusal now includes the JSON-escaped resolved path, including a safe representation of NUL, while retaining the path limit. A focused direct test confirmed the structured refusal includes the offending path. A retry against current source is needed to identify the actual path and choose a contained short machine root if appropriate.

The retained cut's receipt lists 5,842 Cargo manifests, lockfiles, configs, and toolchain files. None of their paths exceeds 256 UTF-16 units under the retained root. This check covers declared recipe input files in that root. It does not cover materialized compiler, generated, or provenance paths.

The exact retry successfully provisioned and version-checked wasm-pack 0.15.0, wasm-bindgen-cli 0.2.129, and the Wasm targets. It then refused the retained cut because its root entry set is a strict subset of the live root entries accepted by the current retained-playground command. This is a different refusal from the long path. A fresh GIS3D run has started through normal admission with those tools ready and the stricter live capture rules.

The fresh run published its descriptor and admitted all 975 Wasm units. It then refused a 258-character GIS Terrain metadata path in the compiler image. An independent build using the installed pinned Cargo and the same new compiler directory layout verified that Cargo emits hashed `.rmeta` files at `build/<package>/<hash>/out/lib<crate>-<hash>.rmeta`. It also verified that an explicit package identity on a dependency edge preserves the Rust extern name when the library target is shorter.

The completed source-admission log exposed eight package names whose default library target names project to paths longer than 256 characters in this backing. Their authored manifest library target names are now shorter. The checks verified eight targets, 38 matching Cargo dependency edges and the native test suite's four cases with 87,160 assertions. The Windows and POSIX path fixture exercises the exact admission rule. Pinned Cargo also linked an inherited workspace dependency through the explicit package edge with the short library target. Updating the original path fixture schema from 1,082 to the present 1,092 admitted rows restored its unrelated inventory test.

A fresh GIS3D retry is running through standard admission on the existing backing. No cache directories or mounted volumes were relocated. Browser and native verdicts still depend on completing the producer.

The running retry captured `53b54cdde723738396045b3ab4390131930cf580d17bb46ffb9e67cc0c5323ee`. The admitted tree contains all eight compact targets and the same 38 explicit or inherited dependency edges. It reached descriptor acquisition on that cut.
