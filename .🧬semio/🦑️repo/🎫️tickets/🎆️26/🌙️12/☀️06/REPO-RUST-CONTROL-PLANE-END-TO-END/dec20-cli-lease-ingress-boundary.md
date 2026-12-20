# CLI leases and compiler ingress ownership

The CLI now reexports the existing leases and compiler-ingress source modules from dedicated Rust package owners, preserving the public `leases` and `compiler_ingress` aliases and their source paths. The original source and inline tests remain in place. The package manifests live beside each natural source at `🏗️build/🔒️leases/⌨️command/📦️packages/🦀️rust/Cargo.toml` and `⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/📦️packages/🦀️rust/Cargo.toml`. Workspace and CLI dependencies and exact lock entries were updated. The leases package name reused its prior stale lock record; its dependency list now matches the actual standalone source.

The current authored Limits source counter with `lib-test` configuration reported:

| Platform | Authored lines | Remaining of 20,000 |
| --- | ---: | ---: |
| Darwin arm64 | 19,518 | 482 |
| Linux x64 | 19,471 | 529 |
| Windows x64 | 19,264 | 736 |

The previous same-host observation was 19,861; the net Darwin decrease is 343, subject to concurrent shared-tree changes. These numbers exclude deferred generated Rust. With the separately estimated 161 generated lines, provisional remaining margins are 321, 368 and 575 respectively; the actual producer must verify its witnesses. The run `20261220T065426006Z-80279-2i8r1v` used the live source counter and selected the platform configurations; it is not an OS runtime test.

Locked offline Cargo metadata with `--no-deps` passed (`20261220T065438179Z-80470-2dd7c9`). Independent Python TOML checks confirmed both package names, workspace membership, CLI edges and the two exact lock dependency sets (`20261220T065451815Z-80821-0g01i0`). No Rust compile, integration execution or full dependency resolution was run. Existing isolated source tests remain owned by their packages and must be run during the next admitted native qualification.
