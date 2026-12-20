# Missing Cargo members

At 12:37 live workspace had eight missing Cargo.toml members. First four, in live order:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🪪️retained/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/📖️help/🗃️data/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧰️direct-tool-declarations/📦️packages/🦀️rust/Cargo.toml`

Compiler ingress and direct-tool-declarations have live Rust source but their entire Rust package directory is absent; retained snapshot and help/data owner directories are absent. None of the four manifests is in local HEAD (git cat-file -e exit 128). This does not prove declarations are stale. Peer exact reads launched on m02, m10, m16, m06 with run IDs 20261220T123738214Z-29886-srnq0x, 20261220T123738200Z-29889-wyayrg, 20261220T123738140Z-29887-avmh90, 20261220T123738257Z-29888-gyi0te; at 12:38 they remain in capacity/promotion before peer results. No source was modified.

## Peer consensus

m02 has all four manifests; m10 corroborates last three, m16 agrees last three and offers a different ingress. Parent independently corroborated m02 ingress with m21. Raw four-row run `20261220T123738214Z-29886-srnq0x`. m02 and m21 agree on retained source, its test, help data source and its build script in runs `20261220T124038618Z-39913-kaschh` and `20261220T124038466Z-39912-nrxlnq`; their respective SHA256 hashes are `761736ff86d61e8658f63c22d4400436e858349df95db47a00dc17c6e854c361`, `17c232d3b1763ef259d9653b35841969a7d73a6bdcbede14b4d1f59c7ef22f49`, `71e69c71ee59936fc8f365ed578294d182eefedec5c18e281321c50636bc96b7`, `70b02a50852f49e50bb51dcaf18c1913104bedfa282bf8c69eb720d9ba36f161`. Retained test includes `retained-ledger.json`; peers agree SHA `7a1dfe2e5a949a908c8bd1f4d2c0717e1f07e6ec0223fb2bcbf8955456ac44de`, raw runs `20261220T124114288Z-41594-vp2ag8` and `20261220T124114211Z-41595-8p30cz`. Other direct retained and help build-script includes exist locally. No source was changed in this audit.
