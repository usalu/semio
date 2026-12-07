# Sourcing Serve Instance Path Failure

Cut `2f8dff7f06e759cf88e80a93013d76e4aedc9320c6ef815e495c4fa08d71528a` published four browser module directories and the activation receipt SHA-256 `664c232e925d3c723d3c839debd2e28969cfadd2d2ae2c034b8bda99a2c36ba6`. The following exact identities appeared in that receipt.

- `sourcing`: `cd9a852e2de61550190b8ab61135b6abc6d50fe7e1281491def1710c0fc16b54`
- `sourcing-module-beams`: `3af1b68f1f12ad6079785dd71a5235bcf0b8c93b4b038db7e97ce056058da34c`
- `sourcing-module-slabs`: `a66611a36e5d86d882bbf1947f5ad582eef125cc745158aa821b9104e26be861`
- `sourcing-module-windows`: `6260fb7777026bd91dc82f4f0bb97c01ffe4e56cde205a53b7e3664da03edbc6`

The native driver sealed compiler provenance, and all four Cargo passes finished successfully. The launched browser child then exited 1 in the instance seed before it opened a listener. The original staging name appended 15 UTF-16 units. Slabs and Beams reach 260 units and Windows reaches 264, while their final paths fit at 245, 245 and 249. Reconstructed candidates are the extensions' generated core Wasm files. The temporary failing directory was removed during cleanup, so this evidence does not distinguish which one was encountered first.

## Real roster projection with compact staging

Projected all existing 2f8 browser module, shim, shard and extension entries into the replacement cut's same-length instance path. The eight ASCII characters reserved for both staging and rollback are included. These are physical source rosters projected into the new path layout. Actual browser startup remains pending.

| Root | Entries | Installed UTF-16 | Staging UTF-16 | Installed UTF-8 bytes | Staging UTF-8 bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| 🧵️shard | 2 | 199 | 199 | 205 | 201 |
| 🪞️vendor | 18 | 241 | 240 | 253 | 248 |
| 🧇️sourcing-module-slabs | 42 | 245 | 229 | 249 | 229 |
| 🪟️sourcing-module-windows | 42 | 249 | 231 | 253 | 231 |
| 🪵️sourcing | 43 | 231 | 228 | 235 | 228 |
| 🪜️sourcing-module-beams | 42 | 245 | 229 | 249 | 229 |
| extensions | 132 | 252 | 250 | 256 | 254 |
