# Retained GIS Scope Comparison

At 15:05 UTC, byte SHA-256 comparison of retained cut 7acf563dff889d93364a684f750e8695724d593fed26285bbf213ec689e728a4 against the live checkout found 1,137 files in each GIS plugin tree, with only the bridge Cargo.lock changed; 46 files in each Hub GIS composition, all identical; and 63 files in each GIS dev variant, with only the services Cargo.lock changed.

Three GIS Map plugin-composition test directories (one file each) and three Hub GIS Map fixture/process test directories (four, one and one files) were identical. The scoped comparison excludes transitive shared framework sources and other repository contracts; it does not assert full build equivalence. No build or test was started.

At 15:07 UTC, a package-key comparison with the Python standard TOML parser showed the same structural change in both Cargo.lock files. Both remove the in-repository semio-os-store-durable-group-commit 0.1.0 package. Both drop edges from semio-os-kernel and semio-os-store-durable-group to that package, from semio-framework-value-native-owned to semio-framework-io-base64, and from semio-plugin-guest-contract to semio-framework-kernel-identity. The compared lockfiles show no registry version changes or new packages. These path dependency changes still matter to exact live closure identity.

At 17:11 UTC a repeat byte comparison found the same inventory and exceptions. The 1,137 GIS plugin files differed only at the bridge Cargo.lock, all 46 Hub GIS composition files were identical, and the 63 GIS dev variant files differed only at the services Cargo.lock. The same six scoped test directories were identical. This comparison still excludes shared transitive framework sources.
