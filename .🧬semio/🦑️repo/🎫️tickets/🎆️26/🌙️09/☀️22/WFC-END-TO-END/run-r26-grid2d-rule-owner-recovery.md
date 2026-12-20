# Grid2D rule-owner split recovery

Browser session 89087 from run 20261220T191612143Z-38367-sou4il failed source admission for semio-s-artifact-wfc-grid2d-create-tile: 33 files against the 32 limit, 54,861 bytes. The captured snapshot and live create-tile mirror had identical SHA-256 e2cb88e39a2f9761da272d4c21fa4a3a54abfb9adf5114705371592e3655ba0f and had lost the earlier rule-owner reexports recorded in run-r10-grid2d-rule-owner.md. Its manifest still depended on the dedicated rule-mutations owner.

The three duplicate change_rule, create_rule and delete_rule modules were narrowly restored as reexports from that owner. The previously lost test-only Rust type identity assertion was also restored in the package root. No manifest or lock changed. The mirror was reread immediately before its three exact block edits.

The existing fixture/SQLite owner test failed before recovery (20261220T195508080Z-70537-u92lhc) and passed afterward, seven assertions (20261220T195552302Z-72258-13hbqm). The actual readRustSourceClosureV1 walker under representative WASI cfg reported 24 files / 41,575 bytes and zero duplicate rule files (20261220T195606704Z-72762-xsitaf). Neighboring Grid3D and WFC3D walkers still report 28 and 29 files, respectively (20261220T195552269Z-72257-ozgbz1, 20261220T195552272Z-72256-zaa28h). Scoped repo limits reported zero over and diff check passed. The native type identity test has not run.

Fresh browser run 20261220T195628215Z-73716-44g7zz was launched after the production mirror edit. The test-only assertion landed two seconds after launch; its inclusion must be checked against the actual captured snapshot and is not required for the production gate.

Fresh browser snapshot 023c9053e163 was subsequently confirmed byte-identical to current live create-tile package root and mirror, including the test-only identity assertion and the production reexports (run 20261220T200142706Z-86205-lcge8j). This confirms source capture, not execution of the test.

The subsequent browser run `20261220T195628215Z-73716-44g7zz` captured the repaired source and reached 767 WASI units before exiting on `NativeBuildReserveShortfallV1` (2047 MiB free, 2048 MiB required). It did not reach the create-tile admission or browser scenario. No Rust diagnostic preceded this infrastructure failure.
