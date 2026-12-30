# Nest3D run source split

The original run package included problem compilation, mesh interchange, scene projection and paint, and the resident solver job. Production browser closure was 276692 bytes / 5080 active lines and the test host reached 365171 bytes / 7195 active lines.

The problem and interchange modules now form `semio-s-artifact-nest-3d-core`. The unchanged scene module forms `semio-s-artifact-nest-3d-scene` and depends on core. The resident run depends on core. The editor-model, v1 viewer and artifact root import the scene package and preserve shared schema/problem types. Existing tests remain with their actual production modules.

The native-build source reader reported 43 browser package closures, zero refusals. Browser source bytes / active lines: run 114990 / 2137; core 82528 / 1797; scene 79727 / 1167. The same reader with host test configuration reported run 150607 / 3029; core 108098 / 2384; scene 107019 / 1803. Repository physical limits reported zero over. This source-reader measurement does not perform type checking.

The 3D and hub Cargo locks include the new path packages and dependency edges, plus the independently introduced channel-presence package. The managed resolver regenerated the 3D lock; a read-only HEAD comparison found nine registry package names changed. Their original HEAD blocks were restored selectively, leaving zero registry name/version differences against HEAD. The pre-action live lock was not independently available because the replica reports the file staged deleted and working untracked. Frozen managed resolver checks for 3D and hub are running. No compiler type check has run.

The focused spatial fill actual-engine driver passed. The stock-preview standalone needed its mock fields updated for existing waiting reservations and held-reservation rows; after that change, the extracted production filter and SQLite reference passed. These checks do not compile the new crate boundary.
