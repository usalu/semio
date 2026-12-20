# Hub Route Manifest

The 13:12 snapshot warned that the Hub route member was unreadable. The live crate and its membership exist; its Cargo.toml contained two identical `semio-hub-admin-routes` keys, which invalidated TOML. Both g1-m07 and g1-m02 supplied valid manifests with one declaration (run 20261220T140029709Z-89204-z0rvnz). Removed only one duplicate and verified the remaining dependency with Python tomllib (run 20261220T140045637Z-89651-hmqdfs).

The existing component run uses an immutable captured source root, so the repair does not alter that candidate. Its log reports a lock-settlement warning; whether a later component step actually invokes Cargo against Hub was not established. No Cargo build was started.
