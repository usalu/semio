# Hub lock refresh

Compared the live lockfile with managed source capture `92d414082fd1` and verified all three missing path edges in their current package manifests. Added only those edges, retaining all other lockfile content. The resulting TOML parses with 5,291 package entries, contains all three edges, and matches the managed refresh byte-for-byte (SHA-256 `d1100fc99ffef81bb9a939ca7e1c29d003416cdd1c5bca1967348f30e75b2be1`). No Cargo build was run.
