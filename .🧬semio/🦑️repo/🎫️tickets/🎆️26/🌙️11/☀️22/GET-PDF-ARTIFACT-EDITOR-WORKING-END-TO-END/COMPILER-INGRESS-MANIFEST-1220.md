# Compiler Ingress Manifest

Installer run `20261220T125757341Z-19683-9qosa8` failed Cargo metadata because held cut `7f11b95c346f` included the compiler ingress workspace member but lacked its `Cargo.toml`. The same manifest was missing live.

Signed peer reads from g1-m17, g1-m11 and g1-m13 agreed on exact manifest SHA-256 `202050eedf178972272651492f4bd753ae9d8e7139a0d34ad79bfcdc4a11a78c`. g1-m14 had a different metadata presentation with the same package name, version, edition and dependency. All four peers' Rust owner and policy match live exactly. The live workspace lists the crate, and the lock contains the same `semio-framework-repo-compiler-ingress` version and `serde_json` dependency. The manifest from the three matching peers was restored byte-for-byte, with no workspace or lock edits.

The manifest's workspace resolves to the actual root and its library path to the existing Rust owner; its policy and neutral test vectors are present. Python tomllib and @iarna/toml independently parsed and checked the package, library and dependency (runs `20261220T131448455Z-86166-e5t5j2` and `20261220T131448476Z-86167-yoasxu`). Scoped repo limits passed. No installer or native compile was started; fresh capture and Cargo metadata remain to be verified. Blocker `g1-m12-986` tracks that validation.
