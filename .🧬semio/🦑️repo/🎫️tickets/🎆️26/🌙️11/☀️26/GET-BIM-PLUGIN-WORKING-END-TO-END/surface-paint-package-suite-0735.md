# Surface paint package suite

The surface suite statically imported a missing paint-packages.test.ts. No authored copy was found among the checked fleet peers, retained local snapshots or history. The replacement tests the live architecture using a neutral fixture of six paint Rust packages and their seven internal dependency edges. It checks declared package identities, existing library source paths, exact internal edges and resolved owner paths. Bun TOML parsing is compared with @iarna/toml, while graphlib independently checks the declared graph is acyclic.

The isolated test passed, 39 assertions (20261227T073458586Z-72711-k0xpcp). It checks source structure, not Rust compilation or paint behavior. No compiler build was started.
