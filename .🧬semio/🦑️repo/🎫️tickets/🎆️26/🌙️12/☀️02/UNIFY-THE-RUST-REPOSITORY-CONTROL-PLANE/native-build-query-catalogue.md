# Native Read-Only Build Catalogue Ownership

The live Windows CLI library reached 18,612 active source lines against its 18,500-line limit. The read-only conformance, SLO and scenario catalogue queries now compile in their own Rust package. The CLI provides its generated listings, language resolver and output stream. The same shared build-argument parser serves the bench comparison and latency commands. The extraction uses the existing benchmark formatter and the same authored tables.

| Locked target | CLI library files | CLI source bytes | CLI active lines |
| --- | ---: | ---: | ---: |
| Windows x64 MSVC | 189 | 2,750,104 | 18,385 |
| Linux ARM64 musl | 187 | 2,741,861 | 18,185 |
| macOS ARM64 | 187 | 2,741,747 | 18,306 |

The new catalogue package measures four files, 146,989 bytes and 264 active lines on each target. All limits and generated-source requirements passed. The six-file roster SHA-256 was `c495335e07428efa9f7386b6ecf449f56004ae4c4ca4ad1696b43ee40aa2ca30` with workspace lock `2354ae9efa955767b19ea011f38d246fee180f2bf434d8e244c73e95c4c9088c`.

The managed final Rust CLI library test replayed every portable output digest and retained handoff. The independent TypeScript oracle and actual post-extraction CLI `22aa75cf8c78` passed 2 tests and 41 assertions, including public commands from outside the checkout. Windows and Linux coverage here is physical source attribution.

[Authored materials](native-build-query-catalogue-materials.txt) · [Cross-target source audit](audit-pinned-project-sources.py) · [Pinned project qualification](native-pinned-project.md)
