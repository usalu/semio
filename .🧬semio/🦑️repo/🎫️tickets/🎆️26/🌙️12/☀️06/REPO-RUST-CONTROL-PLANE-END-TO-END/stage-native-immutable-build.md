# Native immutable Stage build

`repo stage cargo <stage> -- build --frozen` now selects the Rust Stage owner when the manifest, dependency-free lock and staged source replacements satisfy the existing scope. The equivalent `--locked --offline` pair uses the same native request. Stage checks the original file's recorded digest before materializing a replacement and runs registered Repo Cargo with the staged manifest, the existing target-store selection, and the parent Stage's cancellation signal.

The physical fixture verifies a newly produced Cargo archive contains a marker present only in the Stage replacement. A second fixture with a wrong source base proves Cargo is never invoked. The ingress fixture checks refusal of an unlocked request and a custom target directory. The test verifies the original source and lock remain byte-for-byte identical.

| Evidence | Repo run |
| --- | --- |
| Exact Stage Rust module, 8 tests passed including physical offline Cargo and Stage-only artifact contents | `20261217T031206349Z-77156-o9g4u6` |
| Independent SQLite and Python SHA-256 oracle, 12 ingress choices and 13 custody outcomes | `20261217T031045232Z-75790-ymnkj8` |
| Live Stage and CLI library plus both `repo` and `repo-dispatch` binary metadata against the retained q9 closure | `20261217T031348775Z-78425-4mqij0` |

The offline fixture uses a real Cargo child in ticket scratch. The installed public route still depends on the rebuilt frontend and its provisioned compiler and dependency stores. [Previous Stage compiler evidence](stage-native-rust-source-tests.md)
