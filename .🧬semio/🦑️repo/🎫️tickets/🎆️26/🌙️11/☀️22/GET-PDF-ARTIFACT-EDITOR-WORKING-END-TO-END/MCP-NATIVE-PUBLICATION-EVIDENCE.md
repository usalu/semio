# MCP Native Publication Evidence

Run `20261213T025107793Z-75252-4q2z8p` published `.cache/b/r/m/published/2d7eedd7f42494083f0a/release/semio-os-mcp`. A read-only physical inspection found a regular file, one link, mode `0755`, 191,112,352 bytes and SHA-256 `1f547d198082189385472fd7a7549355aa4bddbfb4259877e6952c5f0a4e0994`. The artifact manifest names the MCP Cargo manifest as owner and lists the binary and source receipt.

The `semio.cargo.binary-sources/v1` receipt contains 3,313 source paths, all under the retained `fa550bd5b6a3` cut; the source receipt file SHA-256 is `0c4831bebefba336eb250de08f28b26f600ed4881b1a45523565688b730adfad`. The cut receipt names digest `fa550bd5b6a35a5185b9e6090502491b7ce5b4ed094073cc585a40f08b11df83`. The receipt does not itself carry a source tree digest; its `builtAtMs` is not a completion timestamp.

The retained transcript records MCP Cargo still running after 3,781 seconds and then its source digest consumption; its captured output contains no Cargo `Finished` duration. The first 3,781 seconds are a lower bound, not an exact completion duration. The reclaimed `q703266` lane no longer contains its Cargo log. The subsequent lane `qa82fcf` belongs to the Hub Cargo manifest (`🌎️hub/📦️packages/🦀️rust/Cargo.toml`), with a 2,230-unit artifact plan; it is not the font build.
