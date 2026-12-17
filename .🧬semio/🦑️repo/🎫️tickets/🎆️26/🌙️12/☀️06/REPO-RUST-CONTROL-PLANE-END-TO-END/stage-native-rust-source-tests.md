# Native Stage Tests for Rust Source Changes

`repo stage cargo <stage> -- test --frozen` now uses the native Stage compiler path for an eligible dependency-free Cargo owner. The equivalent explicit `--locked --offline` form remains available. The same owner can check and test a Stage containing existing Rust source replacements without requiring a staged `Cargo.toml`.

The selected manifest and matching lock define the compiler scope. Every staged Rust replacement must be contained below the manifest's owner and must carry the SHA-256 of the current original file as its base. The owner composes the replacement bytes into the bounded physical overlay under the existing exclusive writer. It rechecks the Stage document, complete staged roster, compiled input identities, original checkout and overlay writer before returning a successful receipt. The registered nested Repo Cargo still owns the compiler and target store.

The repository's plain `stage test` runs the declared or affected `test-file` harnesses. The plain `stage typecheck` owns the script and importer gate. Those operations and overlays with additions, deletions or unproven source ownership keep their existing routes.

## Verification

`20261217T025539465Z-63180-dcuszg` passed all eight exact Stage Rust tests, including actual offline Cargo check and test against controlled staged Rust replacements. The test binary observed a test that exists only in the staged source. Other cases rejected a wrong or unrecorded base before child launch and refused success when either the stage source or its overlay changed during the child. The live original files and lock were preserved in the fixture.

`20261217T025605536Z-63494-9t246m` independently derived eight compiler ingress decisions and eleven custody outcomes with SQLite and Python SHA-256. The integrated Repo CLI metadata check passed after the dependency admission and doctor changes in `20261217T025201649Z-59365-266nf0`. It passed again with the staged Rust source and test route in `20261217T025624148Z-63727-qd4hlu`, covering the current CLI library and both actual `repo` and `repo-dispatch` targets against the authenticated q9 dependency closure.

The installed public invocation still needs a rebuilt frontend and the authorized compiler and dependency stores. [Immutable Stage compiler evidence](stage-native-immutable-check.md)
