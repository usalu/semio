# Scene-paint test compilation-unit split

The scene-paint host test closure exceeded the 262,144-byte gate: the live-source limits probe reported 327,810 bytes before the split. Four public-contract suites now have explicit Cargo integration targets at their existing paths: scene_preparation, scene_query, geometry_picking and placement. No test source was copied. The private region suite and private stroke custody suite remain in the library test build because they access owner internals.

After the split, repo limits reports 249,527 bytes out of 262,144 (near, not over). An independent TOML parse resolves all four target paths and a tree-sitter Rust syntax probe reports no syntax errors in the target files. These checks do not prove Cargo feature resolution, privacy or execution. The native compiler remains queued for host capacity and no integration target or remaining library test is claimed passing. The retained library test unit has 12,617 bytes of headroom; more public tests would need a further split rather than growing it past the gate.

Native outline review also fixed a stale MaskedLasso field reference and aligned its collinearity tolerance with TypeScript: for a 1e-8-separated parallel edge with a 1e9 distant endpoint, old native tolerance incorrectly reached 1.78e-6 while TypeScript uses 1.78e-15. A focused native regression was added but has not run.
