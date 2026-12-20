# Cargo Command Leaf Recovery

The live CLI Cargo manifest directly depends on the admission, serve, and test-rust command crates, but their manifests were absent. Fleet peers g1-m07 and g1-m02 supplied matching complete manifests; the admission manifest also matched g1-m03. The files were integrity-checked and exclusively created at their authored paths.

The admission source already matched all three peers. Serve and test-rust live files retained the older nested-module imports; minimal adaptations to standalone imports and the actual launcher APIs made each source exactly match the two agreeing peer implementations. All direct path dependency manifests exist. The admission member was added to the root workspace; the parent owns batch registration of serve and test-rust and lock refresh.

Python tomllib checked the three package names, source paths, SHA-256 identities, and direct referenced files in run 20261220T113620372Z-37423-d3s73v; no directly referenced files were missing. This is a manifest/source oracle, not a Cargo compilation. The peer hashes and dependency existence are captured in runs 20261220T113151227Z-31740-rik097, 20261220T113427636Z-34421-i9vsy0 and 20261220T113451050Z-35151-ik02ph.
